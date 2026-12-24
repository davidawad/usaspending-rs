//! Static endpoint descriptors (one per USAspending route).

use crate::client::Method;
use crate::{Error, Result};

/// Lifecycle of an endpoint as documented upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// Documented and served.
    Live,
    /// Served, but USAspending marks it deprecated (contract header or `@deprecated`).
    Deprecated,
    /// Documented but not served: under development or not routed.
    Unavailable,
}

impl Status {
    /// Lowercase label.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Live => "live",
            Status::Deprecated => "deprecated",
            Status::Unavailable => "unavailable",
        }
    }
}

/// One USAspending endpoint: method, path template and parameter names.
#[derive(Debug, Clone, Copy)]
pub struct Endpoint {
    /// Group (first path segment after `/api/v2/`, or `v1`).
    pub group: &'static str,
    /// Method name within the group (`client.<group>().<name>(..)`).
    pub name: &'static str,
    /// HTTP method.
    pub method: Method,
    /// Path template with `{param}` placeholders, always with a trailing slash.
    pub path: &'static str,
    /// Contract title.
    pub title: &'static str,
    /// Placeholders in `path`, in order.
    pub path_params: &'static [&'static str],
    /// Query parameters (GET endpoints).
    pub query_params: &'static [&'static str],
    /// Top-level JSON body fields (POST endpoints).
    pub body_params: &'static [&'static str],
    /// Contract file under `contracts/`, or `None` for live routes with no contract.
    pub contract: Option<&'static str>,
    /// Lifecycle status.
    pub status: Status,
    /// Example path parameter values from the contract.
    pub example_path: &'static [(&'static str, &'static str)],
    /// Example request body from the contract.
    pub example_body: Option<&'static str>,
}

impl Endpoint {
    /// `group name`, as used by the CLI.
    pub fn id(&self) -> String {
        format!("{} {}", self.group, self.name)
    }

    /// Fill the path template. `lookup` returns the value for a placeholder.
    pub fn render_path<'a>(&self, lookup: impl Fn(&str) -> Option<&'a str>) -> Result<String> {
        self.path_params.iter().try_fold(self.path.to_string(), |acc, p| {
            let v = lookup(p).ok_or_else(|| Error::MissingParam((*p).to_string()))?;
            Ok(acc.replace(&format!("{{{p}}}"), &crate::client::encode_segment(v)))
        })
    }
}

/// Every endpoint.
pub fn all() -> &'static [Endpoint] {
    crate::generated::spec::ENDPOINTS
}

/// Look up an endpoint by group and name.
pub fn find(group: &str, name: &str) -> Result<&'static Endpoint> {
    all()
        .iter()
        .find(|e| e.group == group && e.name == name)
        .ok_or_else(|| Error::UnknownEndpoint(format!("{group} {name}")))
}
