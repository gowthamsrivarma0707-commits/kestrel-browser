use crate::error::ProxyError;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use url::Url;

pub const MAX_HEADER_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct ParsedRequest {
    pub method: String,
    pub target: String,
    pub version: String,
    pub headers: Vec<(String, String)>,
}

pub async fn read_http_head<R: AsyncReadExt + Unpin>(reader: &mut R) -> Result<Option<(ParsedRequest, Vec<u8>)>, ProxyError> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 2048];
    let header_end = loop {
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() >= MAX_HEADER_BYTES {
            return Err(ProxyError::HeadersTooLarge);
        }
        let n = reader.read(&mut chunk).await?;
        if n == 0 {
            if buf.is_empty() {
                return Ok(None);
            }
            return Err(ProxyError::BadRequest("unexpected EOF before header end".into()));
        }
        buf.extend_from_slice(&chunk[..n]);
    };

    let head_bytes = &buf[..header_end];
    let leftover = buf[header_end + 4..].to_vec();
    let head_text = std::str::from_utf8(head_bytes)
        .map_err(|_| ProxyError::BadRequest("non-UTF8 request headers".into()))?;
    let mut lines = head_text.split("\r\n");
    let req_line = lines
        .next()
        .ok_or_else(|| ProxyError::BadRequest("empty request line".into()))?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| ProxyError::BadRequest("missing method".into()))?
        .to_string();
    let target = parts
        .next()
        .ok_or_else(|| ProxyError::BadRequest("missing target".into()))?
        .to_string();
    let version = parts
        .next()
        .ok_or_else(|| ProxyError::BadRequest("missing HTTP version".into()))?
        .to_string();
    if !version.starts_with("HTTP/1.") {
        return Err(ProxyError::NotImplemented(format!("unsupported version {version}")));
    }

    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err(ProxyError::BadRequest("malformed header line".into()));
        };
        headers.push((k.trim().to_string(), v.trim().to_string()));
    }

    Ok(Some((
        ParsedRequest {
            method,
            target,
            version,
            headers,
        },
        leftover,
    )))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Parses `host:port`, `[ipv6]:port`, or bare `host` with a default port.
pub fn parse_authority(raw: &str, default_port: u16) -> Result<(String, u16), ProxyError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(ProxyError::BadRequest("empty authority".into()));
    }
    if let Some(rest) = s.strip_prefix('[') {
        let Some((addr, after)) = rest.split_once(']') else {
            return Err(ProxyError::BadRequest("unclosed IPv6 literal".into()));
        };
        let port = if let Some(p) = after.strip_prefix(':') {
            p.parse::<u16>()
                .map_err(|_| ProxyError::BadRequest("invalid port".into()))?
        } else if after.is_empty() {
            default_port
        } else {
            return Err(ProxyError::BadRequest("invalid IPv6 authority".into()));
        };
        return Ok((addr.to_string(), port));
    }
    if let Some((host, p)) = s.rsplit_once(':') {
        if !host.is_empty() && !host.contains(':') {
            let port = p
                .parse::<u16>()
                .map_err(|_| ProxyError::BadRequest("invalid port".into()))?;
            return Ok((host.to_string(), port));
        }
    }
    Ok((s.to_string(), default_port))
}

/// Resolves an HTTP proxy request target into `(host, port, origin_form_path, full_url)`.
pub fn resolve_http_target(req: &ParsedRequest) -> Result<(String, u16, String, String), ProxyError> {
    if req.target.starts_with("http://") || req.target.starts_with("https://") {
        let u = Url::parse(&req.target)
            .map_err(|_| ProxyError::BadRequest("invalid absolute URI".into()))?;
        let host = u
            .host_str()
            .ok_or_else(|| ProxyError::BadRequest("missing host in URI".into()))?
            .to_string();
        let port = u.port_or_known_default().unwrap_or(80);
        let mut path = u.path().to_string();
        if path.is_empty() {
            path.push('/');
        }
        if let Some(q) = u.query() {
            path.push('?');
            path.push_str(q);
        }
        return Ok((host, port, path, u.to_string()));
    }

    let host_hdr = req
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("host"))
        .map(|(_, v)| v.as_str())
        .ok_or_else(|| ProxyError::BadRequest("missing Host header".into()))?;
    let (host, port) = parse_authority(host_hdr, 80)?;
    let path = if req.target.starts_with('/') {
        req.target.clone()
    } else {
        format!("/{}", req.target)
    };
    let full = if port == 80 {
        format!("http://{host}{path}")
    } else {
        format!("http://{host}:{port}{path}")
    };
    Ok((host, port, path, full))
}

/// Strips hop-by-hop headers and injects Brave/Aegis privacy headers (`Sec-GPC: 1`, `DNT: 1`).
pub fn rewrite_outbound_headers(
    headers: &[(String, String)],
    inject_privacy_headers: bool,
) -> Vec<(String, String)> {
    let mut out = Vec::with_capacity(headers.len() + 3);
    for (k, v) in headers {
        let kl = k.to_ascii_lowercase();
        if matches!(
            kl.as_str(),
            "connection"
                | "proxy-connection"
                | "proxy-authenticate"
                | "proxy-authorization"
                | "keep-alive"
                | "te"
                | "trailer"
                | "upgrade"
        ) {
            continue;
        }
        if inject_privacy_headers && matches!(kl.as_str(), "dnt" | "sec-gpc") {
            continue;
        }
        out.push((k.clone(), v.clone()));
    }
    if inject_privacy_headers {
        out.push(("Sec-GPC".to_string(), "1".to_string()));
        out.push(("DNT".to_string(), "1".to_string()));
    }
    out.push(("Connection".to_string(), "close".to_string()));
    out
}

pub fn serialize_request(
    method: &str,
    origin_path: &str,
    headers: &[(String, String)],
) -> Vec<u8> {
    let mut out = format!("{method} {origin_path} HTTP/1.1\r\n");
    for (k, v) in headers {
        out.push_str(k);
        out.push_str(": ");
        out.push_str(v);
        out.push_str("\r\n");
    }
    out.push_str("\r\n");
    out.into_bytes()
}

pub async fn write_connect_ok<W: AsyncWriteExt + Unpin>(writer: &mut W) -> Result<(), ProxyError> {
    writer
        .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        .await?;
    writer.flush().await?;
    Ok(())
}

pub async fn write_redirect<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    location: &str,
) -> Result<(), ProxyError> {
    let resp = format!(
        "HTTP/1.1 308 Permanent Redirect\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    writer.write_all(resp.as_bytes()).await?;
    writer.flush().await?;
    Ok(())
}

pub async fn write_error<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    err: &ProxyError,
) -> Result<(), ProxyError> {
    let body = format!("{}\n", err);
    let resp = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        err.status_code(),
        err.reason_phrase(),
        body.len(),
        body
    );
    writer.write_all(resp.as_bytes()).await?;
    writer.flush().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_authorities_ipv4_ipv6_and_domains() {
        assert_eq!(parse_authority("example.com:443", 80).unwrap(), ("example.com".into(), 443));
        assert_eq!(parse_authority("example.com", 80).unwrap(), ("example.com".into(), 80));
        assert_eq!(parse_authority("[::1]:8443", 443).unwrap(), ("::1".into(), 8443));
        assert!(parse_authority("example.com:notaport", 80).is_err());
    }

    #[test]
    fn scrubs_hop_by_hop_and_injects_gpc_dnt() {
        let headers = vec![
            ("Host".into(), "example.com".into()),
            ("Proxy-Connection".into(), "keep-alive".into()),
            ("Keep-Alive".into(), "timeout=5".into()),
        ];
        let out = rewrite_outbound_headers(&headers, true);
        assert!(out.iter().all(|(k, _)| !k.eq_ignore_ascii_case("proxy-connection")));
        assert!(out.iter().any(|(k, v)| k == "Sec-GPC" && v == "1"));
        assert!(out.iter().any(|(k, v)| k == "DNT" && v == "1"));
    }
}
