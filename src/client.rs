//! HTTP client: per-client pacing, retry with jittered backoff, JSON in/out.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::endpoint::Endpoint;
use crate::error::truncate;
use crate::{Error, Result};

/// Production API root.
pub const DEFAULT_BASE_URL: &str = "https://api.usaspending.gov";
/// Default minimum spacing between requests from one [`Client`].
///
/// 500 ms: a sweep of every endpoint at 300 ms spacing tripped the Akamai edge
/// (HTTP 403 "Access Denied") for some minutes (2026-12-12).
pub const DEFAULT_MIN_INTERVAL: Duration = Duration::from_millis(500);

/// HTTP method of an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Method {
    /// GET
    Get,
    /// POST
    Post,
    /// PUT
    Put,
    /// PATCH
    Patch,
    /// DELETE
    Delete,
}

impl Method {
    /// Uppercase name.
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
        }
    }

    fn to_reqwest(self) -> reqwest::Method {
        match self {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Patch => reqwest::Method::PATCH,
            Method::Delete => reqwest::Method::DELETE,
        }
    }
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Retry policy for 429, 5xx, Akamai 403 "Access Denied" and transport errors.
#[derive(Debug, Clone, Copy)]
pub struct Retry {
    /// Retries after the first attempt.
    pub max_retries: u32,
    /// First backoff; doubles per attempt.
    pub base: Duration,
    /// Backoff ceiling (before jitter).
    pub max: Duration,
}

impl Default for Retry {
    fn default() -> Self {
        Retry {
            max_retries: 4,
            base: Duration::from_millis(500),
            max: Duration::from_secs(30),
        }
    }
}

impl Retry {
    /// Delay before retry `attempt` (0-based): exponential, capped, with
    /// "equal jitter" (uniform in [d/2, d]).
    pub fn delay(&self, attempt: u32) -> Duration {
        let d = self.base.saturating_mul(1u32 << attempt.min(16)).min(self.max);
        d.mul_f64(0.5 + fastrand::f64() * 0.5)
    }
}

/// Lock-free per-client pacer: each request reserves the next free slot with a
/// CAS and sleeps until it. No mutex, no queue; concurrent callers simply get
/// successive slots.
#[derive(Debug)]
struct Pacer {
    origin: Instant,
    next_ns: AtomicU64,
    interval_ns: u64,
}

impl Pacer {
    fn new(interval: Duration) -> Self {
        Pacer {
            origin: Instant::now(),
            next_ns: AtomicU64::new(0),
            interval_ns: interval.as_nanos().min(u64::MAX as u128) as u64,
        }
    }

    async fn wait(&self) {
        if self.interval_ns == 0 {
            return;
        }
        let now = self.origin.elapsed().as_nanos() as u64;
        let slot = loop {
            let cur = self.next_ns.load(Ordering::Acquire);
            let slot = cur.max(now);
            if self
                .next_ns
                .compare_exchange_weak(cur, slot + self.interval_ns, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                break slot;
            }
        };
        if slot > now {
            tokio::time::sleep(Duration::from_nanos(slot - now)).await;
        }
    }
}

/// Builder for [`Client`].
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    base_url: String,
    min_interval: Duration,
    retry: Retry,
    timeout: Duration,
    user_agent: String,
    http: Option<reqwest::Client>,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        ClientBuilder {
            base_url: DEFAULT_BASE_URL.to_string(),
            min_interval: DEFAULT_MIN_INTERVAL,
            retry: Retry::default(),
            timeout: Duration::from_secs(120),
            user_agent: format!("usaspending-rs/{}", env!("CARGO_PKG_VERSION")),
            http: None,
        }
    }
}

impl ClientBuilder {
    /// API root (default [`DEFAULT_BASE_URL`]). Useful for tests and mirrors.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into().trim_end_matches('/').to_string();
        self
    }
    /// Minimum spacing between requests from this client (default 500 ms).
    pub fn min_interval(mut self, d: Duration) -> Self {
        self.min_interval = d;
        self
    }
    /// Retry policy for 429/5xx/transport errors.
    pub fn retry(mut self, r: Retry) -> Self {
        self.retry = r;
        self
    }
    /// Per-request timeout (default 120 s; search endpoints can be slow).
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = d;
        self
    }
    /// User-Agent header.
    pub fn user_agent(mut self, ua: impl Into<String>) -> Self {
        self.user_agent = ua.into();
        self
    }
    /// Use a preconfigured reqwest client (timeout and user agent are then ignored).
    pub fn http_client(mut self, c: reqwest::Client) -> Self {
        self.http = Some(c);
        self
    }
    /// Build the client.
    pub fn build(self) -> Result<Client> {
        let http = match self.http {
            Some(c) => c,
            None => reqwest::Client::builder()
                .timeout(self.timeout)
                .user_agent(self.user_agent)
                .build()?,
        };
        Ok(Client {
            inner: Arc::new(Inner {
                http,
                base_url: self.base_url,
                pacer: Pacer::new(self.min_interval),
                retry: self.retry,
            }),
        })
    }
}

#[derive(Debug)]
struct Inner {
    http: reqwest::Client,
    base_url: String,
    pacer: Pacer,
    retry: Retry,
}

/// USAspending API client. Cheap to clone; clones share pacing.
///
/// Endpoint groups hang off accessor methods generated from the contracts:
/// `client.search().spending_by_award(&req)`, `client.agency().overview("097", &q)`.
/// [`Client::call`] reaches any endpoint with raw JSON.
#[derive(Debug, Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

impl Client {
    /// Client with defaults (production API, 500 ms pacing, 4 retries).
    pub fn new() -> Result<Self> {
        ClientBuilder::default().build()
    }

    /// Start a [`ClientBuilder`].
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// API root this client talks to.
    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    fn url(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            format!("{}{}", self.inner.base_url, path)
        }
    }

    /// Send one request with pacing and retries; returns the response body text.
    pub async fn request_text(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&Value>,
    ) -> Result<String> {
        let url = self.url(path);
        let retry = self.inner.retry;
        let mut attempt = 0u32;
        loop {
            self.inner.pacer.wait().await;
            let mut rb = self.inner.http.request(method.to_reqwest(), &url);
            if !query.is_empty() {
                rb = rb.query(query);
            }
            if let Some(b) = body {
                rb = rb.json(b);
            }
            let outcome = rb.send().await;
            let retryable_after = match outcome {
                Ok(resp) => {
                    let status = resp.status();
                    if status.is_success() {
                        return Ok(resp.text().await?);
                    }
                    let retry_after = resp
                        .headers()
                        .get(reqwest::header::RETRY_AFTER)
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.trim().parse::<u64>().ok())
                        .map(Duration::from_secs);
                    let code = status.as_u16();
                    let text = resp.text().await.unwrap_or_default();
                    // Akamai answers throttled clients with an HTML 403 "Access Denied".
                    let edge_block = code == 403 && text.contains("Access Denied");
                    let retryable = code == 429 || (500..600).contains(&code) || edge_block;
                    if !retryable || attempt >= retry.max_retries {
                        return Err(Error::Status {
                            method: method.to_string(),
                            url: final_url(&url, query),
                            status: code,
                            body: truncate(&text, 2000),
                        });
                    }
                    retry_after
                }
                Err(e) if (e.is_timeout() || e.is_connect() || e.is_request()) && attempt < retry.max_retries => None,
                Err(e) => return Err(e.into()),
            };
            let backoff = retry.delay(attempt);
            tokio::time::sleep(retryable_after.map_or(backoff, |ra| ra.max(backoff))).await;
            attempt += 1;
        }
    }

    /// Send one request and decode the JSON body into `R`.
    pub async fn request_json<R: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&Value>,
    ) -> Result<R> {
        let text = self.request_text(method, path, query, body).await?;
        let text = if text.trim().is_empty() { "null" } else { text.as_str() };
        serde_json::from_str(text).map_err(|source| Error::Decode {
            url: final_url(&self.url(path), query),
            source,
            snippet: truncate(text, 300),
        })
    }

    /// GET `path` with `query` (any serializable struct or map) into `R`.
    pub async fn get_typed<Q: Serialize + ?Sized, R: DeserializeOwned>(
        &self,
        path: &str,
        query: Option<&Q>,
    ) -> Result<R> {
        let pairs = match query {
            Some(q) => query_pairs(&serde_json::to_value(q).map_err(Error::Encode)?),
            None => Vec::new(),
        };
        self.request_json(Method::Get, path, &pairs, None).await
    }

    /// Send `body` as JSON to `path` and decode the response into `R`.
    pub async fn send_typed<B: Serialize + ?Sized, R: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> Result<R> {
        let v = serde_json::to_value(body).map_err(Error::Encode)?;
        self.request_json(method, path, &[], Some(&v)).await
    }

    /// Call any endpoint with raw JSON.
    ///
    /// `path` supplies values for the endpoint's placeholders; `query` is a JSON
    /// object of query parameters; `body` is the JSON body (POST).
    pub async fn call(
        &self,
        endpoint: &Endpoint,
        path: &[(&str, &str)],
        query: Option<&Value>,
        body: Option<&Value>,
    ) -> Result<Value> {
        let p = endpoint.render_path(|k| path.iter().find(|(n, _)| *n == k).map(|(_, v)| *v))?;
        let pairs = query.map(query_pairs).unwrap_or_default();
        let body = match (endpoint.method, body) {
            (Method::Get, _) => None,
            (_, Some(b)) => Some(b.clone()),
            (_, None) => Some(Value::Object(Default::default())),
        };
        self.request_json(endpoint.method, &p, &pairs, body.as_ref()).await
    }
}

fn final_url(url: &str, query: &[(String, String)]) -> String {
    if query.is_empty() {
        return url.to_string();
    }
    let q: Vec<String> = query
        .iter()
        .map(|(k, v)| format!("{k}={}", encode_segment(v)))
        .collect();
    format!("{url}?{}", q.join("&"))
}

/// Flatten a JSON object into query pairs. Arrays repeat the key; nulls are
/// dropped; nested objects are sent as compact JSON text.
pub fn query_pairs(v: &Value) -> Vec<(String, String)> {
    let scalar = |v: &Value| match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        other => Some(other.to_string()),
    };
    match v {
        Value::Object(m) => m
            .iter()
            .flat_map(|(k, v)| match v {
                Value::Array(items) => items
                    .iter()
                    .filter_map(scalar)
                    .map(|s| (k.clone(), s))
                    .collect::<Vec<_>>(),
                other => scalar(other).map(|s| (k.clone(), s)).into_iter().collect(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Percent-encode a path segment value. `/` is kept (Treasury Account Symbols
/// may contain one and the API routes them unescaped).
pub fn encode_segment(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
