//! Typed async client for every endpoint of the [USAspending.gov API](https://api.usaspending.gov/docs/endpoints).
//!
//! The endpoint wrappers and their request/response types are generated from
//! USAspending's API Blueprint contracts (vendored in `contracts/`) by
//! `scripts/gen_endpoints.py`. Every endpoint is reachable three ways:
//!
//! - typed: `client.<group>().<endpoint>(path params.., &Request) -> Response`
//!   (types live in `generated::<group>::<endpoint>`);
//! - raw: [`Client::call`] with an [`Endpoint`] from [`endpoint::find`] / [`ENDPOINTS`];
//! - paged: [`paging::Pages`] (typed) or [`Client::pages`] (raw).
//!
//! The API is keyless. Each [`Client`] paces its own requests (default 250 ms
//! apart, lock-free) and retries 429/5xx with jittered exponential backoff.
//!
//! ```no_run
//! # async fn demo() -> usaspending::Result<()> {
//! use usaspending::{Client, generated::search::spending_by_award};
//! use serde_json::json;
//!
//! let client = Client::new()?;
//! let req: spending_by_award::Request = serde_json::from_value(json!({
//!     "filters": {"award_type_codes": ["A", "B", "C", "D"],
//!                 "time_period": [{"start_date": "2024-10-01", "end_date": "2025-09-30"}]},
//!     "fields": ["Award ID", "Recipient Name", "Award Amount"],
//!     "limit": 10
//! })).unwrap();
//! let page = client.search().spending_by_award(&req).await?;
//! for row in page.results.unwrap_or_default() {
//!     println!("{:?} {:?}", row.recipient_name, row.award_amount);
//! }
//! # Ok(()) }
//! ```
//!
//! Generated response structs make every field `Option` and keep undeclared
//! fields in `extra`, so contract drift never drops data. Scalars are coerced
//! leniently (see [`lenient`]).

pub mod client;
pub mod codes;
pub mod download;
pub mod endpoint;
pub mod error;
pub mod generated;
pub mod lenient;
pub mod paging;

pub use client::{Client, ClientBuilder, Method, Retry, DEFAULT_BASE_URL, DEFAULT_MIN_INTERVAL};
pub use endpoint::{Endpoint, Status};
pub use error::{Error, Result};
pub use generated::spec::ENDPOINTS;
pub use generated::GROUPS;
