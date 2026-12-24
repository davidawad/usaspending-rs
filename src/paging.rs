//! Pagination over page/`hasNext` and cursor (`last_record_unique_id`) endpoints.
//!
//! USAspending paginates three ways: `page_metadata.hasNext` with a `page`
//! request field, top-level `hasNext`/`page` (federal accounts), and the
//! Elasticsearch cursor `page_metadata.last_record_unique_id` /
//! `last_record_sort_value` on award and transaction search. [`advance`]
//! handles all three from the JSON shapes, so it works for typed and raw calls.

use std::future::Future;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::endpoint::Endpoint;
use crate::{Client, Error, Result};

/// Given the request (query or body) that produced `resp`, return the request
/// for the next page, or `None` when there is no next page.
pub fn advance(req: &Value, resp: &Value) -> Option<Value> {
    let meta = resp.get("page_metadata").filter(|m| m.is_object()).unwrap_or(resp);
    let flag = ["hasNext", "has_next", "has_next_page"]
        .iter()
        .find_map(|k| meta.get(*k).and_then(Value::as_bool));
    let next_num = meta.get("next").and_then(Value::as_i64);
    let has_next = flag.unwrap_or(next_num.is_some());
    if !has_next {
        return None;
    }
    let current = req
        .get("page")
        .and_then(|p| p.as_i64().or_else(|| p.as_str().and_then(|s| s.parse().ok())))
        .or_else(|| meta.get("page").and_then(Value::as_i64))
        .unwrap_or(1);
    let mut next: Map<String, Value> = req.as_object().cloned().unwrap_or_default();
    next.insert(
        "page".into(),
        Value::from(next_num.filter(|n| *n > current).unwrap_or(current + 1)),
    );
    if let Some(id) = meta.get("last_record_unique_id").filter(|v| !v.is_null()) {
        next.insert("last_record_unique_id".into(), id.clone());
        let sort = meta.get("last_record_sort_value").cloned().unwrap_or(Value::Null);
        next.insert("last_record_sort_value".into(), sort);
    }
    Some(Value::Object(next))
}

/// Typed page iterator: calls `fetch(req)` for each page.
///
/// ```no_run
/// # async fn demo() -> usaspending::Result<()> {
/// use usaspending::{Client, paging::Pages, generated::agency::sub_agency};
/// let client = Client::new()?;
/// let mut pages = Pages::new(sub_agency::Request::default(), |req| {
///     let client = client.clone();
///     async move { client.agency().sub_agency("097", &req).await }
/// })
/// .max_pages(3);
/// while let Some(page) = pages.next().await {
///     println!("{:?}", page?.results);
/// }
/// # Ok(()) }
/// ```
pub struct Pages<Req, F> {
    req: Option<Req>,
    fetch: F,
    remaining: Option<usize>,
}

impl<Req, Resp, F, Fut> Pages<Req, F>
where
    Req: Serialize + DeserializeOwned + Clone,
    Resp: Serialize,
    F: FnMut(Req) -> Fut,
    Fut: Future<Output = Result<Resp>>,
{
    /// Start at `req` (its `page`, if any, is the first page).
    pub fn new(req: Req, fetch: F) -> Self {
        Pages {
            req: Some(req),
            fetch,
            remaining: None,
        }
    }

    /// Stop after `n` pages.
    pub fn max_pages(mut self, n: usize) -> Self {
        self.remaining = Some(n);
        self
    }

    /// Fetch the next page; `None` when done.
    pub async fn next(&mut self) -> Option<Result<Resp>> {
        if self.remaining == Some(0) {
            return None;
        }
        let req = self.req.take()?;
        self.remaining = self.remaining.map(|n| n - 1);
        let resp = match (self.fetch)(req.clone()).await {
            Ok(r) => r,
            Err(e) => return Some(Err(e)),
        };
        let step = serde_json::to_value(&req)
            .and_then(|rq| serde_json::to_value(&resp).map(|rs| advance(&rq, &rs)))
            .map_err(Error::Encode);
        match step {
            Ok(Some(next)) => match serde_json::from_value(next) {
                Ok(r) => self.req = Some(r),
                Err(e) => return Some(Err(Error::Encode(e))),
            },
            Ok(None) => {}
            Err(e) => return Some(Err(e)),
        }
        Some(Ok(resp))
    }

    /// Fetch every remaining page.
    pub async fn collect(mut self) -> Result<Vec<Resp>> {
        let mut out = Vec::new();
        while let Some(p) = self.next().await {
            out.push(p?);
        }
        Ok(out)
    }
}

/// Raw page iterator over any endpoint (see [`Client::pages`]).
pub struct RawPages<'a> {
    client: &'a Client,
    endpoint: &'a Endpoint,
    path: Vec<(String, String)>,
    req: Option<Value>,
    remaining: Option<usize>,
}

impl RawPages<'_> {
    /// Stop after `n` pages.
    pub fn max_pages(mut self, n: usize) -> Self {
        self.remaining = Some(n);
        self
    }

    /// Fetch the next page; `None` when done.
    pub async fn next(&mut self) -> Option<Result<Value>> {
        if self.remaining == Some(0) {
            return None;
        }
        let req = self.req.take()?;
        self.remaining = self.remaining.map(|n| n - 1);
        let path: Vec<(&str, &str)> = self.path.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        let is_get = self.endpoint.method == crate::Method::Get;
        let resp = if is_get {
            self.client.call(self.endpoint, &path, Some(&req), None).await
        } else {
            self.client.call(self.endpoint, &path, None, Some(&req)).await
        };
        match resp {
            Ok(v) => {
                self.req = advance(&req, &v);
                Some(Ok(v))
            }
            Err(e) => Some(Err(e)),
        }
    }
}

impl Client {
    /// Iterate pages of any endpoint. `req` is the query object (GET) or body (POST).
    pub fn pages<'a>(&'a self, endpoint: &'a Endpoint, path: &[(&str, &str)], req: Value) -> RawPages<'a> {
        RawPages {
            client: self,
            endpoint,
            path: path.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            req: Some(if req.is_null() { Value::Object(Map::new()) } else { req }),
            remaining: None,
        }
    }
}
