use aegis_network::NetworkError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProxyError {
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("blocked by policy: {0}")]
    Forbidden(String),
    #[error("request headers too large")]
    HeadersTooLarge,
    #[error("method not implemented: {0}")]
    NotImplemented(String),
    #[error("upstream error: {0}")]
    BadGateway(String),
    #[error("upstream timeout")]
    GatewayTimeout,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl ProxyError {
    pub fn status_code(&self) -> u16 {
        match self {
            Self::BadRequest(_) => 400,
            Self::Forbidden(_) => 403,
            Self::HeadersTooLarge => 431,
            Self::NotImplemented(_) => 501,
            Self::BadGateway(_) => 502,
            Self::GatewayTimeout => 504,
            Self::Io(_) => 502,
        }
    }

    pub fn reason_phrase(&self) -> &'static str {
        match self.status_code() {
            400 => "Bad Request",
            403 => "Forbidden",
            431 => "Request Header Fields Too Large",
            501 => "Not Implemented",
            504 => "Gateway Timeout",
            _ => "Bad Gateway",
        }
    }
}

impl From<NetworkError> for ProxyError {
    fn from(err: NetworkError) -> Self {
        Self::Forbidden(err.to_string())
    }
}
