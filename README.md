# usaspending-rs

Query US federal spending from Rust or the command line: all 181 USAspending.gov endpoints, typed, with no API key.

![Some of the search endpoints, listed offline](docs/showcase/endpoints.png)

*Real output; more in [docs/showcase.md](docs/showcase.md).*

Typed async Rust client and CLI for every endpoint of the [USAspending.gov API](https://api.usaspending.gov/docs/endpoints): awards, transactions, subawards, agencies, federal accounts, recipients, disaster spending, references, reporting, and bulk downloads.

The wrappers are generated from USAspending's own API Blueprint contracts (vendored in `contracts/`, CC0, pinned in `contracts/UPSTREAM`). That gives 181 endpoints: one per contract action (178 files), plus `assistance_listing` split into its two routes, plus two live bulk-download routes that have no contract.

## Install

```bash
cargo install --git https://github.com/davidawad/usaspending-rs
```

Library (crate name `usaspending`):

```toml
usaspending-rs = { git = "https://github.com/davidawad/usaspending-rs", default-features = false }
```

## Library

```rust
use usaspending::{Client, generated::search::spending_by_award, paging::Pages};
use serde_json::json;

let client = Client::new()?;                       // 500 ms pacing, 4 retries
let req: spending_by_award::Request = serde_json::from_value(json!({
    "filters": {"award_type_codes": usaspending::codes::CONTRACTS,
                "time_period": [{"start_date": "2024-10-01", "end_date": "2025-09-30"}]},
    "fields": ["Award ID", "Recipient Name", "Award Amount"],
    "limit": 100
}))?;
let pages = Pages::new(req, |r| {
    let c = client.clone();
    async move { c.search().spending_by_award(&r).await }
}).max_pages(5).collect().await?;
```

- Typed: `client.<group>().<endpoint>(path params.., &Request)`. The types live in `usaspending::generated::<group>::<endpoint>::{Request, Response, ..}`.
- Raw: `client.call(usaspending::endpoint::find("agency", "overview")?, &[("toptier_code", "097")], None, None)` returns `serde_json::Value`.
- Paging: `paging::Pages` (typed) or `client.pages(..)` (raw). Both handle `page_metadata.hasNext`, top-level `hasNext`/`next`, `has_next_page`, and the `last_record_unique_id`/`last_record_sort_value` cursor.
- Downloads: start a job (`client.download().awards(..)`), then `client.wait_for_download(file_name, poll, timeout)`.
- `usaspending::ENDPOINTS` lists every endpoint with its method, path, parameters, contract file, status and contract examples.

In generated types every field is an `Option`, and undeclared fields are kept in `extra`. Scalars are coerced leniently (a numeric string into an `f64` field, a number into a `String` field), so contract drift neither fails a decode nor drops data. Endpoints USAspending deprecates carry `#[deprecated]`.

## CLI

```bash
usaspending endpoints                                  # all 181: method, path, group, name, status
usaspending agency overview 097
usaspending agency budget_function 086 --set fiscal_year=2025 --set limit=5
usaspending search spending_by_award --example         # the contract's example body
usaspending search spending_by_award --json @body.json --pages 0   # every page, one JSON per line
usaspending call GET /api/v2/references/toptier_agencies/
```

`--json` takes an inline body, `@file`, or `-` for stdin. `--set k=v` merges top-level fields; each value is parsed as JSON and falls back to a string. For GET endpoints the same object becomes the query string. Global options: `--base-url` (`USASPENDING_BASE_URL`), `--interval-ms` (`USASPENDING_INTERVAL_MS`), `--compact`.

## Politeness

Each `Client` (and its clones) spaces its requests at least `min_interval` apart. The default is 500 ms, enforced by a lock-free slot reservation, with no global lock or concurrency cap. 429, 5xx, transport errors and Akamai's HTML 403 "Access Denied" are retried with capped exponential backoff and equal jitter, honoring `Retry-After`. A full sweep at 300 ms spacing tripped the Akamai edge for several minutes, which is why the default is 500 ms.

## Endpoint status

| Status | Endpoints |
| --- | --- |
| deprecated | `recipient duns_list`, `recipient duns_overview`, `search spending_by_category_recipient_duns`, `autocomplete awarding_agency`, `autocomplete funding_agency`, `v1 references_filter`, `v1 references_hash` |
| unavailable | `llm filter_search` (under development, 401), `agency def_code` and `federal_accounts available_program_activities` (contract exists, route does not: 404) |

v1 endpoints other than `references/filter` and `references/hash` return 410 Gone and have no contract, so they are not wrapped.

## Regenerating

```bash
# update contracts/ from fedspendingtransparency/usaspending-api, bump contracts/UPSTREAM, then
just gen
python3 -I scripts/live_sweep.py /tmp/sweep && python3 -I scripts/trim_fixtures.py /tmp/sweep
just ci
```

## Related crates

[`converge-embassy-usaspending`](https://crates.io/crates/converge-embassy-usaspending) is a USAspending adapter for its own framework. This crate wraps the whole API and stands alone. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later. The vendored contracts are CC0 (`contracts/LICENSE-CC0`).
