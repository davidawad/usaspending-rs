//! Error type.

/// Result alias for this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong talking to USAspending.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Transport failure (DNS, TLS, connect, timeout) after all retries.
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    /// The API answered with a non-success status (after retries for 429/5xx).
    #[error("{method} {url}: HTTP {status}: {body}")]
    Status {
        /// HTTP method.
        method: String,
        /// Full request URL.
        url: String,
        /// HTTP status code.
        status: u16,
        /// Response body, truncated to 2000 characters.
        body: String,
    },
    /// The response was not the JSON shape the typed wrapper expected.
    /// Use [`crate::Client::call`] for the raw [`serde_json::Value`].
    #[error("decoding {url}: {source}; body starts: {snippet}")]
    Decode {
        /// Full request URL.
        url: String,
        /// Underlying serde error.
        source: serde_json::Error,
        /// First 300 characters of the body.
        snippet: String,
    },
    /// A request value could not be serialized.
    #[error("encoding request: {0}")]
    Encode(serde_json::Error),
    /// A path parameter was not supplied.
    #[error("missing path parameter `{0}`")]
    MissingParam(String),
    /// No endpoint matches the given group/name.
    #[error("unknown endpoint `{0}`")]
    UnknownEndpoint(String),
    /// A bulk download job failed or timed out.
    #[error("download {file}: {reason}")]
    Download {
        /// The `file_name` of the job.
        file: String,
        /// Why it stopped.
        reason: String,
    },
    /// Bad caller input.
    #[error("invalid argument: {0}")]
    Invalid(String),
}

pub(crate) fn truncate(s: &str, n: usize) -> String {
    match s.char_indices().nth(n) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}
