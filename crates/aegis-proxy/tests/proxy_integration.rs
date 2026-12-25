use aegis_network::{NetworkController, NetworkPolicy, RoutingMode};
use aegis_proxy::{start_proxy, ProxyConfig, Socks5Connector, TransportRouter, UpstreamConnector};
use fluxdl_shields::ShieldsEngine;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;

async fn spawn_echo_http_server() -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = vec![0u8; 4096];
                let n = s.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    req.len(),
                    req
                );
                let _ = s.write_all(resp.as_bytes()).await;
            });
        }
    });
    addr
}

async fn send_raw(addr: std::net::SocketAddr, req: &str) -> String {
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out).await;
    String::from_utf8_lossy(&out).to_string()
}

#[tokio::test]
async fn http_proxy_forwards_and_injects_privacy_headers() {
    let upstream = spawn_echo_http_server().await;
    let net = Arc::new(RwLock::new(NetworkController::new(NetworkPolicy::default())));
    let shields = Arc::new(RwLock::new(ShieldsEngine::with_baseline()));
    let proxy = start_proxy(
        ProxyConfig {
            https_upgrade: false,
            ..Default::default()
        },
        TransportRouter::new(net),
        shields,
    )
    .await
    .unwrap();

    let req = format!("GET http://{upstream}/hello HTTP/1.1\r\nHost: {upstream}\r\n\r\n");
    let resp = send_raw(proxy.local_addr(), &req).await;
    assert!(resp.starts_with("HTTP/1.1 200 OK"));
    assert!(resp.contains("Sec-GPC: 1"));
    assert!(resp.contains("DNT: 1"));
    assert!(proxy.stats().allowed_requests >= 1);
    proxy.shutdown();
}

#[tokio::test]
async fn http_proxy_redirects_https_and_strips_tracking_params() {
    let net = Arc::new(RwLock::new(NetworkController::new(NetworkPolicy::default())));
    let shields = Arc::new(RwLock::new(ShieldsEngine::with_baseline()));
    let proxy = start_proxy(ProxyConfig::default(), TransportRouter::new(net), shields)
        .await
        .unwrap();

    let req = "GET http://example.com/news?utm_source=x&fbclid=abc&page=2 HTTP/1.1\r\nHost: example.com\r\n\r\n";
    let resp = send_raw(proxy.local_addr(), req).await;
    assert!(resp.starts_with("HTTP/1.1 308 Permanent Redirect"));
    assert!(resp.contains("Location: https://example.com/news?page=2"));
    assert_eq!(proxy.stats().redirected_requests, 1);
    proxy.shutdown();
}

#[tokio::test]
async fn kill_switch_and_onion_guard_return_403() {
    let net = Arc::new(RwLock::new(NetworkController::new(NetworkPolicy::default())));
    let shields = Arc::new(RwLock::new(ShieldsEngine::with_baseline()));
    let proxy = start_proxy(
        ProxyConfig::default(),
        TransportRouter::new(Arc::clone(&net)),
        shields,
    )
    .await
    .unwrap();

    let onion_req = "CONNECT duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion:443 HTTP/1.1\r\nHost: duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion:443\r\n\r\n";
    let onion_resp = send_raw(proxy.local_addr(), onion_req).await;
    assert!(onion_resp.starts_with("HTTP/1.1 403 Forbidden"));
    assert_eq!(proxy.stats().onion_blocks, 1);

    // Switch to fail-closed Tor mode with Tor disconnected.
    net.write().await.policy.mode = RoutingMode::Tor;
    let blocked_req = "CONNECT example.com:443 HTTP/1.1\r\nHost: example.com:443\r\n\r\n";
    let blocked_resp = send_raw(proxy.local_addr(), blocked_req).await;
    assert!(blocked_resp.starts_with("HTTP/1.1 403 Forbidden"));
    assert_eq!(proxy.stats().kill_switch_blocks, 1);
    proxy.shutdown();
}

#[tokio::test]
async fn malformed_request_returns_400() {
    let net = Arc::new(RwLock::new(NetworkController::new(NetworkPolicy::default())));
    let shields = Arc::new(RwLock::new(ShieldsEngine::with_baseline()));
    let proxy = start_proxy(ProxyConfig::default(), TransportRouter::new(net), shields)
        .await
        .unwrap();
    let resp = send_raw(proxy.local_addr(), "GARBAGE\r\n\r\n").await;
    assert!(resp.starts_with("HTTP/1.1 400 Bad Request"));
    proxy.shutdown();
}

#[tokio::test]
async fn socks5_connector_uses_remote_domain_dns_and_proxies_traffic() {
    let target = spawn_echo_http_server().await;
    let socks_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let socks_addr = socks_listener.local_addr().unwrap();

    let captured_atyp = Arc::new(RwLock::new(0u8));
    let captured_host = Arc::new(RwLock::new(String::new()));
    let cap_a = Arc::clone(&captured_atyp);
    let cap_h = Arc::clone(&captured_host);

    tokio::spawn(async move {
        let (mut client, _) = socks_listener.accept().await.unwrap();
        let mut greet = [0u8; 4];
        client.read_exact(&mut greet).await.unwrap();
        assert_eq!(&greet, &[0x05, 0x02, 0x00, 0x02]);
        client.write_all(&[0x05, 0x00]).await.unwrap();

        let mut hdr = [0u8; 4];
        client.read_exact(&mut hdr).await.unwrap();
        *cap_a.write().await = hdr[3];
        assert_eq!(hdr[3], 0x03); // remote DNS domain name

        let mut len = [0u8; 1];
        client.read_exact(&mut len).await.unwrap();
        let mut name = vec![0u8; len[0] as usize];
        client.read_exact(&mut name).await.unwrap();
        *cap_h.write().await = String::from_utf8(name).unwrap();
        let mut port_buf = [0u8; 2];
        client.read_exact(&mut port_buf).await.unwrap();
        let port = u16::from_be_bytes(port_buf);

        let mut upstream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        client
            .write_all(&[0x05, 0x00, 0x00, 0x01, 127, 0, 0, 1, 0, 0])
            .await
            .unwrap();
        let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
    });

    let conn = Socks5Connector::new(socks_addr.to_string());
    let mut s = conn
        .connect(aegis_proxy::ConnectRequest {
            host: "remote.example.test".to_string(),
            port: target.port(),
            isolation_key: Some("fp:remote.example.test".into()),
            timeout: std::time::Duration::from_secs(5),
        })
        .await
        .unwrap();

    s.write_all(b"GET /ok HTTP/1.1\r\nHost: remote.example.test\r\n\r\n")
        .await
        .unwrap();
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp).await;
    assert!(String::from_utf8_lossy(&resp).starts_with("HTTP/1.1 200 OK"));
    assert_eq!(*captured_atyp.read().await, 0x03);
    assert_eq!(captured_host.read().await.as_str(), "remote.example.test");
}

#[tokio::test]
async fn socks5_connector_sends_rfc1929_isolation_auth() {
    let target = spawn_echo_http_server().await;
    let socks_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let socks_addr = socks_listener.local_addr().unwrap();
    let captured_user = Arc::new(RwLock::new(String::new()));
    let captured_user_task = Arc::clone(&captured_user);

    tokio::spawn(async move {
        let (mut cli, _) = socks_listener.accept().await.unwrap();
        // Read VER, NMETHODS
        let mut head = [0u8; 2];
        cli.read_exact(&mut head).await.unwrap();
        assert_eq!(head[0], 0x05);
        let mut methods = vec![0u8; head[1] as usize];
        cli.read_exact(&mut methods).await.unwrap();
        assert!(methods.contains(&0x02), "expected RFC 1929 method offer");
        // Select USERNAME/PASSWORD (0x02)
        cli.write_all(&[0x05, 0x02]).await.unwrap();

        // Read RFC 1929 auth frame
        let mut ver_ulen = [0u8; 2];
        cli.read_exact(&mut ver_ulen).await.unwrap();
        assert_eq!(ver_ulen[0], 0x01);
        let mut uname = vec![0u8; ver_ulen[1] as usize];
        cli.read_exact(&mut uname).await.unwrap();
        let mut plen = [0u8; 1];
        cli.read_exact(&mut plen).await.unwrap();
        let mut pass = vec![0u8; plen[0] as usize];
        cli.read_exact(&mut pass).await.unwrap();
        *captured_user_task.write().await = String::from_utf8_lossy(&uname).to_string();
        cli.write_all(&[0x01, 0x00]).await.unwrap();

        // Read CONNECT request
        let mut req_head = [0u8; 4];
        cli.read_exact(&mut req_head).await.unwrap();
        assert_eq!(req_head[3], 0x03);
        let mut dlen = [0u8; 1];
        cli.read_exact(&mut dlen).await.unwrap();
        let mut host = vec![0u8; dlen[0] as usize];
        cli.read_exact(&mut host).await.unwrap();
        let mut port_b = [0u8; 2];
        cli.read_exact(&mut port_b).await.unwrap();

        let mut upstream = TcpStream::connect(target).await.unwrap();
        cli.write_all(&[0x05, 0x00, 0x00, 0x01, 127, 0, 0, 1, 0, 0])
            .await
            .unwrap();
        let _ = tokio::io::copy_bidirectional(&mut cli, &mut upstream).await;
    });

    let mut s = aegis_proxy::Socks5Connector::new(socks_addr.to_string())
        .connect(aegis_proxy::ConnectRequest {
            host: "isolated.example.test".to_string(),
            port: target.port(),
            isolation_key: Some("fp:isolated.example.test".into()),
            timeout: std::time::Duration::from_secs(5),
        })
        .await
        .unwrap();

    s.write_all(b"GET /iso HTTP/1.1\r\nHost: isolated.example.test\r\n\r\n")
        .await
        .unwrap();
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp).await;
    assert!(String::from_utf8_lossy(&resp).starts_with("HTTP/1.1 200 OK"));
    assert_eq!(*captured_user.read().await, "fp:isolated.example.test");
}

#[tokio::test]
async fn https_connect_tunnel_proxies_bidirectional_traffic() {
    let echo = spawn_echo_http_server().await;
    let net = Arc::new(RwLock::new(NetworkController::new(NetworkPolicy::default())));
    let shields = Arc::new(RwLock::new(ShieldsEngine::with_baseline()));
    let proxy = start_proxy(ProxyConfig::default(), TransportRouter::new(net), shields)
        .await
        .unwrap();

    let mut s = TcpStream::connect(proxy.local_addr()).await.unwrap();
    let connect = format!("CONNECT {echo} HTTP/1.1\r\nHost: {echo}\r\n\r\n");
    s.write_all(connect.as_bytes()).await.unwrap();
    let mut head = [0u8; 64];
    let n = s.read(&mut head).await.unwrap();
    assert!(String::from_utf8_lossy(&head[..n]).starts_with("HTTP/1.1 200 Connection Established"));

    s.write_all(b"GET /tunneled HTTP/1.1\r\nHost: local\r\n\r\n")
        .await
        .unwrap();
    let mut body = Vec::new();
    let _ = s.read_to_end(&mut body).await;
    assert!(String::from_utf8_lossy(&body).contains("/tunneled"));
    assert_eq!(proxy.stats().connect_tunnels, 1);
    proxy.shutdown();
}
