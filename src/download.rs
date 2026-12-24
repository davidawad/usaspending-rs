//! Helpers for the asynchronous download endpoints (`/api/v2/download/*`,
//! `/api/v2/bulk_download/awards/`): start a job, then poll its status.

use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::{Client, Error, Method, Result};

impl Client {
    /// Poll `GET /api/v2/download/status/?file_name=..` until the job reports
    /// `finished` (returns the final status JSON, which carries `file_url`),
    /// `failed` (error), or `timeout` elapses.
    pub async fn wait_for_download(&self, file_name: &str, poll: Duration, timeout: Duration) -> Result<Value> {
        let start = Instant::now();
        let query = crate::client::query_pairs(&json!({ "file_name": file_name }));
        loop {
            let v: Value = self
                .request_json(Method::Get, "/api/v2/download/status/", &query, None)
                .await?;
            match v.get("status").and_then(Value::as_str) {
                Some("finished") => return Ok(v),
                Some("failed") => {
                    let msg = v.get("message").and_then(Value::as_str).unwrap_or("failed").to_string();
                    return Err(Error::Download {
                        file: file_name.into(),
                        reason: msg,
                    });
                }
                _ if start.elapsed() >= timeout => {
                    return Err(Error::Download {
                        file: file_name.into(),
                        reason: format!("timed out after {timeout:?}"),
                    })
                }
                _ => tokio::time::sleep(poll).await,
            }
        }
    }
}
