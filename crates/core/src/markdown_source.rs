//! Validates and loads bounded Markdown from inline text, local paths, or public HTTPS URLs.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde::Deserialize;
use thiserror::Error;
use url::Url;

const MARKDOWN_MAX_BYTES: usize = 1024 * 1024;
const SOURCE_LABEL_MAX_BYTES: usize = 4 * 1024;
const REMOTE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REDIRECTS: usize = 3;

/// Selects a local or remote source containing Markdown text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MarkdownSource {
    /// Reads an explicitly supplied filesystem path.
    Path { path: PathBuf },
    /// Fetches a guarded public HTTPS URL.
    Url { url: String },
}

/// Bounded UTF-8 Markdown resolved before a BAML call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedMarkdown {
    content: String,
    source_label: Option<String>,
    requires_local_provider: bool,
}

impl LoadedMarkdown {
    /// Returns the resolved Markdown text.
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Returns the canonical path or final URL, when loaded from a source.
    pub fn source_label(&self) -> Option<&str> {
        self.source_label.as_deref()
    }

    /// Returns whether this source must remain on a local model provider.
    pub fn requires_local_provider(&self) -> bool {
        self.requires_local_provider
    }
}

/// Failure while validating or loading Markdown input.
#[derive(Debug, Error)]
pub enum MarkdownSourceError {
    /// Inline/source selection is missing or ambiguous.
    #[error("invalid Markdown input: {0}")]
    InvalidInput(String),
    /// A local path could not be safely read.
    #[error("Markdown path error: {0}")]
    Path(String),
    /// A remote URL could not be safely fetched.
    #[error("Markdown URL error: {0}")]
    Url(String),
    /// The response media type is not Markdown-compatible text.
    #[error("unsupported Markdown content type: {0}")]
    UnsupportedContentType(String),
    /// The source exceeds the one MiB input bound.
    #[error("Markdown source exceeds the 1 MiB limit")]
    TooLarge,
    /// The loaded bytes are not valid UTF-8.
    #[error("Markdown source is not valid UTF-8")]
    InvalidUtf8,
}

/// Resolves exactly one inline, local-path, or remote-URL Markdown input.
pub async fn resolve_markdown_input(
    markdown: Option<String>,
    source: Option<MarkdownSource>,
) -> Result<LoadedMarkdown, MarkdownSourceError> {
    match (markdown, source) {
        (Some(markdown), None) => load_inline(markdown),
        (None, Some(MarkdownSource::Path { path })) => {
            run_blocking_source("path", move || load_path(&path)).await
        }
        (None, Some(MarkdownSource::Url { url })) => {
            run_blocking_source("URL", move || load_url(&url)).await
        }
        (None, None) => Err(MarkdownSourceError::InvalidInput(
            "exactly one of markdown or source is required".to_string(),
        )),
        (Some(_), Some(_)) => Err(MarkdownSourceError::InvalidInput(
            "markdown and source are mutually exclusive".to_string(),
        )),
    }
}

async fn run_blocking_source(
    source_kind: &'static str,
    load: impl FnOnce() -> Result<LoadedMarkdown, MarkdownSourceError> + Send + 'static,
) -> Result<LoadedMarkdown, MarkdownSourceError> {
    static LOAD_LIMIT: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let semaphore = LOAD_LIMIT
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(4)))
        .clone();
    tokio::time::timeout(REMOTE_TIMEOUT, async move {
        let permit = semaphore.acquire_owned().await.map_err(|error| {
            MarkdownSourceError::InvalidInput(format!("source loader unavailable: {error}"))
        })?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            load()
        })
        .await
        .map_err(|error| MarkdownSourceError::InvalidInput(error.to_string()))?
    })
    .await
    .map_err(|_| match source_kind {
        "path" => MarkdownSourceError::Path("Markdown path load timed out".to_string()),
        _ => MarkdownSourceError::Url("Markdown URL load timed out".to_string()),
    })?
}

fn load_url(value: &str) -> Result<LoadedMarkdown, MarkdownSourceError> {
    let mut url = validate_remote_url(value)?;

    for redirect_count in 0..=MAX_REDIRECTS {
        let addresses = resolve_public_addresses(&url)?;
        let agent = ureq::AgentBuilder::new()
            .timeout(REMOTE_TIMEOUT)
            .timeout_connect(REMOTE_TIMEOUT)
            .timeout_read(REMOTE_TIMEOUT)
            .timeout_write(REMOTE_TIMEOUT)
            .https_only(true)
            .redirects(0)
            .resolver(move |_address: &str| Ok(addresses.clone()))
            .build();
        match agent.get(url.as_str()).call() {
            Ok(response) => {
                validate_content_type(response.header("Content-Type"), &url)?;
                if response
                    .header("Content-Length")
                    .and_then(|value| value.parse::<usize>().ok())
                    .is_some_and(|length| length > MARKDOWN_MAX_BYTES)
                {
                    return Err(MarkdownSourceError::TooLarge);
                }
                let content = read_remote_markdown(response.into_reader())?;
                return Ok(LoadedMarkdown {
                    content,
                    source_label: Some(sanitized_url_label(&url)),
                    requires_local_provider: false,
                });
            }
            Err(ureq::Error::Status(301 | 302 | 303 | 307 | 308, response)) => {
                if redirect_count == MAX_REDIRECTS {
                    return Err(MarkdownSourceError::Url(
                        "remote Markdown exceeded three redirects".to_string(),
                    ));
                }
                let location = response.header("Location").ok_or_else(|| {
                    MarkdownSourceError::Url("redirect is missing a Location header".to_string())
                })?;
                let redirected = url
                    .join(location)
                    .map_err(|error| MarkdownSourceError::Url(error.to_string()))?;
                url = validate_remote_url(redirected.as_str())?;
            }
            Err(error) => return Err(MarkdownSourceError::Url(error.to_string())),
        }
    }

    Err(MarkdownSourceError::Url(
        "remote Markdown redirect handling failed".to_string(),
    ))
}

fn sanitized_url_label(url: &Url) -> String {
    let mut source_label = url.clone();
    source_label.set_query(None);
    source_label.set_fragment(None);
    source_label.to_string()
}

fn validate_remote_url(value: &str) -> Result<Url, MarkdownSourceError> {
    if value.len() > SOURCE_LABEL_MAX_BYTES || value.chars().any(char::is_control) {
        return Err(MarkdownSourceError::Url(
            "URL is invalid or exceeds the 4 KiB limit".to_string(),
        ));
    }
    let url = Url::parse(value).map_err(|error| MarkdownSourceError::Url(error.to_string()))?;
    if url.scheme() != "https" {
        return Err(MarkdownSourceError::Url(
            "remote Markdown requires HTTPS".to_string(),
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(MarkdownSourceError::Url(
            "remote Markdown URL must not contain credentials".to_string(),
        ));
    }
    if url.port_or_known_default() != Some(443) || url.port().is_some_and(|port| port != 443) {
        return Err(MarkdownSourceError::Url(
            "remote Markdown URL must use port 443".to_string(),
        ));
    }
    Ok(url)
}

fn resolve_public_addresses(url: &Url) -> Result<Vec<std::net::SocketAddr>, MarkdownSourceError> {
    let host = url
        .host_str()
        .ok_or_else(|| MarkdownSourceError::Url("URL is missing a host".to_string()))?;
    let addresses = (host, 443)
        .to_socket_addrs()
        .map_err(|error| MarkdownSourceError::Url(error.to_string()))?
        .collect::<Vec<_>>();
    if addresses.is_empty() || addresses.iter().any(|address| !is_public_ip(address.ip())) {
        return Err(MarkdownSourceError::Url(
            "remote Markdown URL must resolve only to the public network".to_string(),
        ));
    }
    Ok(addresses)
}

fn is_public_ip(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_ipv4(address),
        IpAddr::V6(address) => is_public_ipv6(address),
    }
}

fn is_public_ipv4(address: Ipv4Addr) -> bool {
    let [a, b, c, d] = address.octets();
    !(a == 0
        || a == 10
        || a == 127
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 0 && c == 0 && !matches!(d, 9 | 10))
        || (a == 192 && b == 0 && c == 2)
        || (a == 192 && b == 88 && c == 99)
        || (a == 192 && b == 168)
        || (a == 198 && matches!(b, 18 | 19 | 51))
        || (a == 203 && b == 0)
        || a >= 224)
}

fn is_public_ipv6(address: Ipv6Addr) -> bool {
    let segments = address.segments();
    segments[0] & 0xe000 == 0x2000
        && !(segments[0] == 0x2001 && segments[1] < 0x0200)
        && !(segments[0] == 0x2001 && segments[1] == 0x0db8)
        && segments[0] != 0x2002
        && !(segments[0] == 0x3fff && segments[1] <= 0x0fff)
}

fn validate_content_type(content_type: Option<&str>, url: &Url) -> Result<(), MarkdownSourceError> {
    let Some(content_type) = content_type else {
        let extension = url
            .path()
            .rsplit('.')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        return if matches!(extension.as_str(), "md" | "markdown") {
            Ok(())
        } else {
            Err(MarkdownSourceError::UnsupportedContentType(
                "missing Content-Type".to_string(),
            ))
        };
    };
    let media_type = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if matches!(
        media_type.as_str(),
        "text/markdown"
            | "text/x-markdown"
            | "text/plain"
            | "application/markdown"
            | "application/x-markdown"
    ) {
        Ok(())
    } else {
        Err(MarkdownSourceError::UnsupportedContentType(media_type))
    }
}

fn read_remote_markdown(reader: impl Read) -> Result<String, MarkdownSourceError> {
    read_markdown(reader).map_err(|error| match error {
        MarkdownSourceError::Path(message) => MarkdownSourceError::Url(message),
        other => other,
    })
}

fn load_inline(markdown: String) -> Result<LoadedMarkdown, MarkdownSourceError> {
    validate_markdown(&markdown)?;
    Ok(LoadedMarkdown {
        content: markdown,
        source_label: None,
        requires_local_provider: false,
    })
}

fn load_path(path: &Path) -> Result<LoadedMarkdown, MarkdownSourceError> {
    let path_text = path
        .to_str()
        .ok_or_else(|| MarkdownSourceError::Path("path is not valid UTF-8".to_string()))?;
    if path_text.len() > SOURCE_LABEL_MAX_BYTES || path_text.chars().any(char::is_control) {
        return Err(MarkdownSourceError::Path(
            "path is invalid or exceeds the 4 KiB limit".to_string(),
        ));
    }
    let canonical = path
        .canonicalize()
        .map_err(|error| MarkdownSourceError::Path(error.to_string()))?;
    let file = open_local_file(path)?;
    let metadata = file
        .metadata()
        .map_err(|error| MarkdownSourceError::Path(error.to_string()))?;
    if !metadata.is_file() {
        return Err(MarkdownSourceError::Path(
            "source path is not a regular file".to_string(),
        ));
    }
    if metadata.len() > MARKDOWN_MAX_BYTES as u64 {
        return Err(MarkdownSourceError::TooLarge);
    }
    let content = read_markdown(file)?;
    let source_label = canonical
        .to_str()
        .ok_or_else(|| MarkdownSourceError::Path("canonical path is not UTF-8".to_string()))?
        .to_string();
    Ok(LoadedMarkdown {
        content,
        source_label: Some(source_label),
        requires_local_provider: true,
    })
}

fn open_local_file(path: &Path) -> Result<File, MarkdownSourceError> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    options
        .open(path)
        .map_err(|error| MarkdownSourceError::Path(error.to_string()))
}

fn read_markdown(reader: impl Read) -> Result<String, MarkdownSourceError> {
    let mut bytes = Vec::new();
    reader
        .take((MARKDOWN_MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| MarkdownSourceError::Path(error.to_string()))?;
    if bytes.len() > MARKDOWN_MAX_BYTES {
        return Err(MarkdownSourceError::TooLarge);
    }
    let content = String::from_utf8(bytes).map_err(|_| MarkdownSourceError::InvalidUtf8)?;
    validate_markdown(&content)?;
    Ok(content)
}

fn validate_markdown(markdown: &str) -> Result<(), MarkdownSourceError> {
    if markdown.trim().is_empty() {
        return Err(MarkdownSourceError::InvalidInput(
            "Markdown input must not be empty".to_string(),
        ));
    }
    if markdown.len() > MARKDOWN_MAX_BYTES {
        return Err(MarkdownSourceError::TooLarge);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    #[tokio::test]
    async fn markdown_source_loads_inline_and_explicit_paths() {
        let inline = resolve_markdown_input(Some("# Inline".into()), None)
            .await
            .expect("inline Markdown should load");
        assert_eq!(inline.content(), "# Inline");
        assert_eq!(inline.source_label(), None);
        assert!(!inline.requires_local_provider());

        let directory = tempdir().expect("temporary directory");
        let path = directory.path().join("guide.md");
        fs::write(&path, "# File\n").expect("write Markdown fixture");
        let loaded =
            resolve_markdown_input(None, Some(MarkdownSource::Path { path: path.clone() }))
                .await
                .expect("explicit Markdown path should load");
        let canonical = path.canonicalize().expect("canonical fixture path");
        assert_eq!(loaded.content(), "# File\n");
        assert_eq!(loaded.source_label(), canonical.to_str());
        assert!(loaded.requires_local_provider());

        assert!(resolve_markdown_input(None, None).await.is_err());
        assert!(
            resolve_markdown_input(
                Some("# Duplicate".into()),
                Some(MarkdownSource::Path { path })
            )
            .await
            .is_err()
        );
    }

    #[tokio::test]
    async fn markdown_source_rejects_unsafe_urls_and_bounds_remote_text() {
        for (url, expected) in [
            ("http://example.com/guide.md", "HTTPS"),
            ("https://user:secret@example.com/guide.md", "credentials"),
            ("https://127.0.0.1/guide.md", "public network"),
            ("https://example.com:8443/guide.md", "port 443"),
        ] {
            let error = resolve_markdown_input(
                None,
                Some(MarkdownSource::Url {
                    url: url.to_string(),
                }),
            )
            .await
            .expect_err("unsafe URL must fail before fetching");
            assert!(
                error.to_string().contains(expected),
                "{url} should mention {expected}: {error}"
            );
        }

        let markdown_url = Url::parse("https://example.com/guide.md").expect("Markdown URL");
        assert!(validate_content_type(Some("text/markdown; charset=utf-8"), &markdown_url).is_ok());
        assert!(validate_content_type(None, &markdown_url).is_ok());
        assert!(validate_content_type(Some("application/json"), &markdown_url).is_err());
        assert!(validate_content_type(Some("text/html"), &markdown_url).is_err());
        assert!(
            read_remote_markdown(std::io::Cursor::new(vec![b'a'; MARKDOWN_MAX_BYTES + 1])).is_err()
        );
        assert!(read_remote_markdown(std::io::Cursor::new(vec![0xff])).is_err());

        for address in [
            "192.88.99.1",
            "64:ff9b:1::1",
            "100::1",
            "2001:db8::1",
            "2002::1",
            "3fff::1",
            "fc00::1",
            "fe80::1",
            "fec0::1",
            "ff00::1",
        ] {
            let address = address.parse::<IpAddr>().expect("special-purpose address");
            assert!(!is_public_ip(address), "{address} must not be fetched");
        }
        assert!(is_public_ip("8.8.8.8".parse().expect("public IPv4")));
        assert!(is_public_ip(
            "2606:4700:4700::1111".parse().expect("public IPv6")
        ));
        let signed = Url::parse("https://example.com/guide.md?token=secret#section")
            .expect("signed Markdown URL");
        assert_eq!(sanitized_url_label(&signed), "https://example.com/guide.md");
    }
}
