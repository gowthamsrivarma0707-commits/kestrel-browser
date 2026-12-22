use crate::types::{AddMode, Protocol};
use thiserror::Error;
use url::Url;

const VIDEO_HOSTS: &[&str] = &[
    "youtube.com",
    "youtu.be",
    "vimeo.com",
    "dailymotion.com",
    "twitch.tv",
    "tiktok.com",
    "twitter.com",
    "x.com",
    "instagram.com",
    "reddit.com",
    "soundcloud.com",
];

#[derive(Debug, Error)]
pub enum ClassifyError {
    #[error("empty link")]
    Empty,
    #[error("unsupported link scheme or format: {0}")]
    Unsupported(String),
}

pub fn classify_link(raw: &str, mode: AddMode) -> Result<Protocol, ClassifyError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ClassifyError::Empty);
    }

    if mode == AddMode::Video {
        return Ok(Protocol::Video);
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("magnet:") {
        return Ok(Protocol::Magnet);
    }

    if lower.starts_with("file://") {
        if lower.ends_with(".torrent") {
            return Ok(Protocol::TorrentFile);
        }
        return Err(ClassifyError::Unsupported(trimmed.to_string()));
    }

    if lower.ends_with(".torrent") && !lower.contains("://") {
        return Ok(Protocol::TorrentFile);
    }

    let parsed = Url::parse(trimmed).map_err(|_| ClassifyError::Unsupported(trimmed.to_string()))?;
    match parsed.scheme() {
        "ftp" | "ftps" => Ok(Protocol::Ftp),
        "http" | "https" => {
            let path_l = parsed.path().to_ascii_lowercase();
            if mode == AddMode::Torrent || path_l.ends_with(".torrent") {
                return Ok(Protocol::TorrentUrl);
            }
            if mode == AddMode::Http {
                return Ok(Protocol::Http);
            }
            // Route HLS/DASH streaming manifests through yt-dlp concurrent fragment downloader.
            if path_l.ends_with(".m3u8") || path_l.ends_with(".mpd") {
                return Ok(Protocol::Video);
            }
            if let Some(host) = parsed.host_str() {
                let host_l = host.to_ascii_lowercase();
                if VIDEO_HOSTS
                    .iter()
                    .any(|vh| host_l == *vh || host_l.ends_with(&format!(".{vh}")))
                {
                    return Ok(Protocol::Video);
                }
            }
            Ok(Protocol::Http)
        }
        other => Err(ClassifyError::Unsupported(format!("scheme '{other}'"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_supported_links() {
        assert_eq!(
            classify_link("magnet:?xt=urn:btih:0123456789abcdef&dn=Ubuntu", AddMode::Auto).unwrap(),
            Protocol::Magnet
        );
        assert_eq!(
            classify_link("/tmp/linux.torrent", AddMode::Auto).unwrap(),
            Protocol::TorrentFile
        );
        assert_eq!(
            classify_link("file:///home/user/test.torrent", AddMode::Auto).unwrap(),
            Protocol::TorrentFile
        );
        assert_eq!(
            classify_link("https://example.com/file.torrent", AddMode::Auto).unwrap(),
            Protocol::TorrentUrl
        );
        assert_eq!(
            classify_link("https://example.com/archive.tar.gz", AddMode::Auto).unwrap(),
            Protocol::Http
        );
        assert_eq!(
            classify_link("ftp://mirror.example.com/pub/file.iso", AddMode::Auto).unwrap(),
            Protocol::Ftp
        );
        assert_eq!(
            classify_link("ftps://secure.example.com/data.bin", AddMode::Auto).unwrap(),
            Protocol::Ftp
        );
        assert_eq!(
            classify_link("https://www.youtube.com/watch?v=abc", AddMode::Auto).unwrap(),
            Protocol::Video
        );
        assert_eq!(
            classify_link("https://example.com/custom-video", AddMode::Video).unwrap(),
            Protocol::Video
        );
    }

    #[test]
    fn rejects_empty_and_unknown_schemes() {
        assert!(classify_link("   ", AddMode::Auto).is_err());
        assert!(classify_link("javascript:alert(1)", AddMode::Auto).is_err());
    }
}
