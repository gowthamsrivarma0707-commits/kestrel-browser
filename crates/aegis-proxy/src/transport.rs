use crate::error::ProxyError;
use aegis_network::{NetworkController, RouteDecision};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct ConnectRequest {
    pub host: String,
    pub port: u16,
    pub isolation_key: Option<String>,
    pub timeout: Duration,
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Modular upstream transport boundary so Direct, SOCKS5 (Tor / WireGuard daemon),
/// and future in-process `arti-client` / `boringtun` backends share the exact same pipeline.
pub trait UpstreamConnector: Send + Sync {
    fn connect(&self, req: ConnectRequest) -> BoxFuture<'_, Result<TcpStream, ProxyError>>;
}

/// Direct TCP connector (used only when authorized by [`NetworkController`]).
#[derive(Debug, Default, Clone)]
pub struct DirectConnector;

impl UpstreamConnector for DirectConnector {
    fn connect(&self, req: ConnectRequest) -> BoxFuture<'_, Result<TcpStream, ProxyError>> {
        Box::pin(async move {
            let addr = format!("{}:{}", req.host, req.port);
            match tokio::time::timeout(req.timeout, TcpStream::connect(&addr)).await {
                Ok(Ok(stream)) => {
                    let _ = stream.set_nodelay(true);
                    Ok(stream)
                }
                Ok(Err(e)) => Err(ProxyError::BadGateway(format!("connect {addr} failed: {e}"))),
                Err(_) => Err(ProxyError::GatewayTimeout),
            }
        })
    }
}

/// Real RFC 1928 SOCKS5 connector using remote DNS (`ATYP=0x03`) so `.onion` addresses
/// and hostname lookups never leak locally.
#[derive(Debug, Clone)]
pub struct Socks5Connector {
    pub proxy_addr: String,
}

impl Socks5Connector {
    pub fn new(proxy_addr: impl Into<String>) -> Self {
        Self {
            proxy_addr: proxy_addr.into(),
        }
    }
}

impl UpstreamConnector for Socks5Connector {
    fn connect(&self, req: ConnectRequest) -> BoxFuture<'_, Result<TcpStream, ProxyError>> {
        let proxy_addr = self.proxy_addr.clone();
        Box::pin(async move {
            let mut stream = match tokio::time::timeout(req.timeout, TcpStream::connect(&proxy_addr)).await {
                Ok(Ok(s)) => s,
                Ok(Err(e)) => {
                    return Err(ProxyError::BadGateway(format!(
                        "SOCKS5 proxy {proxy_addr} unreachable: {e}"
                    )));
                }
                Err(_) => return Err(ProxyError::GatewayTimeout),
            };
            let _ = stream.set_nodelay(true);

            // Greeting: when an isolation_key is present, offer both NO AUTH (0x00)
            // and RFC 1929 USERNAME/PASSWORD (0x02) so Tor daemons automatically isolate
            // circuits per first-party site (`IsolateSOCKSAuth`).
            let handshake = async {
                let iso = req.isolation_key.as_deref().filter(|s| !s.is_empty());
                if iso.is_some() {
                    stream.write_all(&[0x05, 0x02, 0x00, 0x02]).await?;
                } else {
                    stream.write_all(&[0x05, 0x01, 0x00]).await?;
                }
                let mut greet_resp = [0u8; 2];
                stream.read_exact(&mut greet_resp).await?;
                if greet_resp[0] != 0x05 {
                    return Err(ProxyError::BadGateway("SOCKS5 greeting rejected".into()));
                }
                match greet_resp[1] {
                    0x00 => {}
                    0x02 => {
                        let uname = iso.unwrap_or("kestrel").as_bytes();
                        let ulen = uname.len().min(255);
                        let passwd = b"kestrel";
                        let mut auth = Vec::with_capacity(3 + ulen + passwd.len());
                        auth.push(0x01); // RFC 1929 auth version
                        auth.push(ulen as u8);
                        auth.extend_from_slice(&uname[..ulen]);
                        auth.push(passwd.len() as u8);
                        auth.extend_from_slice(passwd);
                        stream.write_all(&auth).await?;
                        let mut auth_resp = [0u8; 2];
                        stream.read_exact(&mut auth_resp).await?;
                        if auth_resp[0] != 0x01 || auth_resp[1] != 0x00 {
                            return Err(ProxyError::BadGateway(
                                "SOCKS5 RFC 1929 isolation auth rejected".into(),
                            ));
                        }
                    }
                    _ => return Err(ProxyError::BadGateway("SOCKS5 auth method rejected".into())),
                }

                // CONNECT request with domain name (ATYP=0x03) so proxy resolves DNS remotely.
                let host_bytes = req.host.as_bytes();
                if host_bytes.is_empty() || host_bytes.len() > 255 {
                    return Err(ProxyError::BadRequest("invalid hostname length for SOCKS5".into()));
                }
                let mut cmd = Vec::with_capacity(7 + host_bytes.len());
                cmd.extend_from_slice(&[0x05, 0x01, 0x00, 0x03, host_bytes.len() as u8]);
                cmd.extend_from_slice(host_bytes);
                cmd.extend_from_slice(&req.port.to_be_bytes());
                stream.write_all(&cmd).await?;

                let mut rep = [0u8; 4];
                stream.read_exact(&mut rep).await?;
                if rep[0] != 0x05 || rep[1] != 0x00 {
                    return Err(ProxyError::BadGateway(format!(
                        "SOCKS5 CONNECT rejected (REP=0x{:02x})",
                        rep[1]
                    )));
                }
                // Consume variable-length BND.ADDR + BND.PORT
                match rep[3] {
                    0x01 => {
                        let mut skip = [0u8; 6];
                        stream.read_exact(&mut skip).await?;
                    }
                    0x03 => {
                        let mut len = [0u8; 1];
                        stream.read_exact(&mut len).await?;
                        let mut skip = vec![0u8; len[0] as usize + 2];
                        stream.read_exact(&mut skip).await?;
                    }
                    0x04 => {
                        let mut skip = [0u8; 18];
                        stream.read_exact(&mut skip).await?;
                    }
                    other => {
                        return Err(ProxyError::BadGateway(format!(
                            "unknown SOCKS5 ATYP 0x{other:02x}"
                        )));
                    }
                }
                Ok::<TcpStream, ProxyError>(stream)
            };

            match tokio::time::timeout(req.timeout, handshake).await {
                Ok(res) => res,
                Err(_) => Err(ProxyError::GatewayTimeout),
            }
        })
    }
}

/// Central policy-enforcing router wrapping [`NetworkController`] and pluggable connectors.
#[derive(Clone)]
pub struct TransportRouter {
    network: Arc<RwLock<NetworkController>>,
    direct: Arc<dyn UpstreamConnector>,
    tor_override: Option<Arc<dyn UpstreamConnector>>,
    wg_override: Option<Arc<dyn UpstreamConnector>>,
}

impl TransportRouter {
    pub fn new(network: Arc<RwLock<NetworkController>>) -> Self {
        Self {
            network,
            direct: Arc::new(DirectConnector),
            tor_override: None,
            wg_override: None,
        }
    }

    pub fn with_tor_connector(mut self, connector: Arc<dyn UpstreamConnector>) -> Self {
        self.tor_override = Some(connector);
        self
    }

    pub fn with_wireguard_connector(mut self, connector: Arc<dyn UpstreamConnector>) -> Self {
        self.wg_override = Some(connector);
        self
    }

    pub fn network(&self) -> Arc<RwLock<NetworkController>> {
        Arc::clone(&self.network)
    }

    pub async fn connect_authorized(
        &self,
        host: &str,
        port: u16,
        first_party_host: Option<&str>,
        timeout: Duration,
    ) -> Result<(TcpStream, RouteDecision), ProxyError> {
        let (decision, tor_addr, wg_addr) = {
            let guard = self.network.read().await;
            let dec = guard.authorize(host, first_party_host)?;
            (
                dec,
                guard.policy.tor_socks_addr.clone(),
                guard.policy.wg_socks_addr.clone(),
            )
        };

        let req = |iso: Option<String>| ConnectRequest {
            host: host.to_string(),
            port,
            isolation_key: iso,
            timeout,
        };

        let stream = match decision.clone() {
            RouteDecision::AllowDirect => self.direct.connect(req(None)).await?,
            RouteDecision::AllowViaTor { isolation_key } => {
                if let Some(ref custom) = self.tor_override {
                    custom.connect(req(Some(isolation_key))).await?
                } else {
                    Socks5Connector::new(tor_addr)
                        .connect(req(Some(isolation_key)))
                        .await?
                }
            }
            RouteDecision::AllowViaWireGuard => {
                if let Some(ref custom) = self.wg_override {
                    custom.connect(req(None)).await?
                } else if let Some(addr) = wg_addr {
                    Socks5Connector::new(addr).connect(req(None)).await?
                } else {
                    return Err(ProxyError::Forbidden(
                        "WireGuard upstream SOCKS5 address is not configured".into(),
                    ));
                }
            }
            RouteDecision::AllowViaTorOverWireGuard { isolation_key } => {
                // Use Tor SOCKS5 when no chained connector is attached yet.
                if let Some(ref custom) = self.tor_override {
                    custom.connect(req(Some(isolation_key))).await?
                } else {
                    Socks5Connector::new(tor_addr)
                        .connect(req(Some(isolation_key)))
                        .await?
                }
            }
        };

        Ok((stream, decision))
    }
}
