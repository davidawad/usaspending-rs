//! Live smoke tests against api.usaspending.gov. Run with `cargo test -- --ignored`.

use serde_json::json;
use usaspending::{endpoint, Client};

#[tokio::test]
#[ignore = "network"]
async fn live_reference_and_agency() {
    let c = Client::new().unwrap();
    let agencies = c.references().toptier_agencies(&Default::default()).await.unwrap();
    assert!(agencies.results.unwrap_or_default().len() > 50);
    let ov = c.agency().overview("097", &Default::default()).await.unwrap();
    assert_eq!(ov.toptier_code.as_deref(), Some("097"));
}

#[tokio::test]
#[ignore = "network"]
async fn live_award_search_typed_and_paged() {
    let c = Client::new().unwrap();
    let req: usaspending::generated::search::spending_by_award::Request = serde_json::from_value(json!({
        "filters": {"award_type_codes": usaspending::codes::CONTRACTS,
                    "time_period": [{"start_date": "2025-10-01", "end_date": "2026-09-30"}]},
        "fields": ["Award ID", "Recipient Name", "Award Amount"],
        "limit": 5, "page": 1
    }))
    .unwrap();
    let pages = usaspending::paging::Pages::new(req, |r| {
        let c = c.clone();
        async move { c.search().spending_by_award(&r).await }
    })
    .max_pages(2)
    .collect()
    .await
    .unwrap();
    assert_eq!(pages.len(), 2);
    assert!(pages[0].results.as_ref().is_some_and(|r| !r.is_empty()));
}

#[tokio::test]
#[ignore = "network"]
async fn live_raw_call_every_group_example() {
    let c = Client::new().unwrap();
    for (g, n) in [
        ("awards", "last_updated"),
        ("disaster", "overview"),
        ("references", "def_codes"),
    ] {
        let e = endpoint::find(g, n).unwrap();
        let v = c.call(e, &[], None, None).await.unwrap();
        assert!(v.is_object(), "{g} {n}");
    }
}
