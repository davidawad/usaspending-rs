//! Offline client behaviour: pacing, retries, errors, paging, typed decode.

mod common;

use std::time::Duration;

use serde_json::{json, Value};
use usaspending::{endpoint, paging, Client, Error, Retry};

fn fast_retry() -> Retry {
    Retry {
        max_retries: 3,
        base: Duration::from_millis(5),
        max: Duration::from_millis(20),
    }
}

#[tokio::test]
async fn retries_5xx_and_429_then_succeeds() {
    let (url, seen) = common::serve(vec![
        (503, "{}".into()),
        (429, "{}".into()),
        (200, r#"{"results": [], "messages": []}"#.into()),
    ])
    .await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .retry(fast_retry())
        .build()
        .unwrap();
    let e = endpoint::find("references", "toptier_agencies").unwrap();
    let v = c.call(e, &[], None, None).await.unwrap();
    assert_eq!(v["results"], json!([]));
    assert_eq!(seen.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn client_errors_are_not_retried() {
    let (url, seen) = common::serve(vec![(400, r#"{"detail":"bad"}"#.into())]).await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .retry(fast_retry())
        .build()
        .unwrap();
    let e = endpoint::find("references", "toptier_agencies").unwrap();
    match c.call(e, &[], None, None).await {
        Err(Error::Status { status: 400, body, .. }) => assert!(body.contains("bad")),
        other => panic!("expected 400, got {other:?}"),
    }
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn retries_give_up_after_max() {
    let (url, seen) = common::serve(vec![(502, "{}".into())]).await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .retry(fast_retry())
        .build()
        .unwrap();
    let e = endpoint::find("references", "toptier_agencies").unwrap();
    assert!(matches!(
        c.call(e, &[], None, None).await,
        Err(Error::Status { status: 502, .. })
    ));
    assert_eq!(seen.lock().unwrap().len(), 4);
}

#[tokio::test]
async fn requests_are_paced_per_client_even_when_concurrent() {
    let (url, seen) = common::serve(vec![(200, "{}".into())]).await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::from_millis(80))
        .build()
        .unwrap();
    let e = endpoint::find("references", "award_types").unwrap();
    let calls = (0..3).map(|_| {
        let c = c.clone();
        tokio::spawn(async move { c.call(e, &[], None, None).await.unwrap() })
    });
    for h in calls.collect::<Vec<_>>() {
        h.await.unwrap();
    }
    let mut at: Vec<_> = seen.lock().unwrap().iter().map(|s| s.at).collect();
    at.sort();
    assert_eq!(at.len(), 3);
    for w in at.windows(2) {
        assert!(w[1] - w[0] >= Duration::from_millis(70), "gap {:?}", w[1] - w[0]);
    }
}

#[tokio::test]
async fn typed_get_sends_query_and_path() {
    let body = r#"{"toptier_code":"086","fiscal_year":2024,"page_metadata":{"page":1,"next":null,"previous":null,
        "hasNext":false,"hasPrevious":false,"total":1,"limit":10},"results":[{"name":"Health","obligated_amount":"12.5",
        "gross_outlay_amount":3,"children":[]}],"messages":[],"surprise":true}"#;
    let (url, seen) = common::serve(vec![(200, body.into())]).await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .build()
        .unwrap();
    let req = usaspending::generated::agency::budget_function::Request {
        fiscal_year: Some(2024),
        limit: Some(10),
        ..Default::default()
    };
    let r = c.agency().budget_function("086", &req).await.unwrap();
    let line = seen.lock().unwrap()[0].request_line.clone();
    assert!(line.starts_with("GET /api/v2/agency/086/budget_function/?"), "{line}");
    assert!(line.contains("fiscal_year=2024") && line.contains("limit=10"), "{line}");
    assert_eq!(r.fiscal_year, Some(2024));
    let row = &r.results.unwrap()[0];
    assert_eq!(row.obligated_amount, Some(12.5), "numeric string coerced");
    assert_eq!(row.gross_outlay_amount, Some(3.0));
    assert_eq!(
        r.extra.get("surprise"),
        Some(&Value::Bool(true)),
        "undeclared fields kept"
    );
}

#[tokio::test]
async fn typed_post_sends_json_body() {
    let (url, seen) = common::serve(vec![(
        200,
        r#"{"results":[{"code":"336411","name":"Aircraft"}]}"#.into(),
    )])
    .await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .build()
        .unwrap();
    let req: usaspending::generated::autocomplete::naics::Request =
        serde_json::from_value(json!({"search_text": "aircraft", "limit": 5})).unwrap();
    c.autocomplete().naics(&req).await.unwrap();
    let s = seen.lock().unwrap()[0].clone();
    assert!(s.request_line.starts_with("POST /api/v2/autocomplete/naics/"));
    let sent: Value = serde_json::from_str(&s.body).unwrap();
    assert_eq!(sent, json!({"search_text": "aircraft", "limit": 5}));
}

#[tokio::test]
async fn decode_errors_carry_url_and_snippet() {
    let (url, _) = common::serve(vec![(200, "<html>oops</html>".into())]).await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .build()
        .unwrap();
    match c.references().award_types().await {
        Err(Error::Decode { url, snippet, .. }) => {
            assert!(url.ends_with("/api/v2/references/award_types/"));
            assert!(snippet.contains("oops"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn advance_page_metadata() {
    let req = json!({"filters": {}, "page": 2});
    let resp = json!({"page_metadata": {"page": 2, "hasNext": true}});
    assert_eq!(paging::advance(&req, &resp).unwrap()["page"], 3);
    let done = json!({"page_metadata": {"page": 3, "hasNext": false}});
    assert!(paging::advance(&req, &done).is_none());
}

#[test]
fn advance_top_level_and_next_number() {
    let resp = json!({"page": 1, "hasNext": true, "next": 2, "results": []});
    assert_eq!(paging::advance(&json!({}), &resp).unwrap()["page"], 2);
    let resp = json!({"page_metadata": {"page": 4, "next": 5, "previous": 3}});
    assert_eq!(paging::advance(&json!({"page": 4}), &resp).unwrap()["page"], 5);
    let resp = json!({"page_metadata": {"page": 5, "next": null}});
    assert!(paging::advance(&json!({"page": 5}), &resp).is_none());
    assert!(
        paging::advance(&json!({}), &json!({"results": []})).is_none(),
        "unpaged endpoints stop"
    );
}

#[test]
fn advance_carries_cursor() {
    let resp = json!({"page_metadata": {"page": 1, "hasNext": true,
        "last_record_unique_id": 123, "last_record_sort_value": "2024-01-01"}});
    let next = paging::advance(&json!({"page": 1, "limit": 100}), &resp).unwrap();
    assert_eq!(next["last_record_unique_id"], 123);
    assert_eq!(next["last_record_sort_value"], "2024-01-01");
    assert_eq!(next["limit"], 100);
}

#[tokio::test]
async fn raw_pages_follow_has_next() {
    let (url, seen) = common::serve(vec![
        (
            200,
            r#"{"page_metadata":{"page":1,"hasNext":true},"results":[1]}"#.into(),
        ),
        (
            200,
            r#"{"page_metadata":{"page":2,"hasNext":false},"results":[2]}"#.into(),
        ),
    ])
    .await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .build()
        .unwrap();
    let e = endpoint::find("search", "spending_by_award").unwrap();
    let mut pages = c.pages(e, &[], json!({"limit": 1}));
    let mut got = Vec::new();
    while let Some(p) = pages.next().await {
        got.push(p.unwrap()["results"][0].clone());
    }
    assert_eq!(got, vec![json!(1), json!(2)]);
    let bodies: Vec<Value> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| serde_json::from_str(&s.body).unwrap())
        .collect();
    assert_eq!(bodies[1]["page"], 2);
}

#[tokio::test]
async fn typed_pages_follow_has_next() {
    let page = |n: i64, more: bool| {
        format!(
            r#"{{"toptier_code":"097","fiscal_year":2024,"page_metadata":{{"page":{n},"hasNext":{more}}},"results":[]}}"#
        )
    };
    let (url, seen) = common::serve(vec![(200, page(1, true)), (200, page(2, true)), (200, page(3, false))]).await;
    let c = Client::builder()
        .base_url(url)
        .min_interval(Duration::ZERO)
        .build()
        .unwrap();
    use usaspending::generated::agency::sub_agency;
    let pages = paging::Pages::new(sub_agency::Request::default(), |req| {
        let c = c.clone();
        async move { c.agency().sub_agency("097", &req).await }
    });
    assert_eq!(pages.collect().await.unwrap().len(), 3);
    assert!(seen.lock().unwrap()[2].request_line.contains("page=3"));
}

#[test]
fn query_pairs_and_encoding() {
    let pairs = usaspending::client::query_pairs(&json!({"a": 1, "b": ["x", "y"], "c": null, "d": true}));
    assert_eq!(
        pairs,
        vec![
            ("a".into(), "1".into()),
            ("b".into(), "x".into()),
            ("b".into(), "y".into()),
            ("d".into(), "true".into())
        ]
    );
    assert_eq!(usaspending::client::encode_segment("a b/c?"), "a%20b/c%3F");
}

#[test]
fn retry_delay_is_bounded_and_jittered() {
    let r = Retry {
        max_retries: 5,
        base: Duration::from_millis(100),
        max: Duration::from_secs(1),
    };
    for a in 0..10 {
        let d = r.delay(a);
        let cap = Duration::from_millis(100 * (1u64 << a.min(16))).min(Duration::from_secs(1));
        assert!(d >= cap / 2 && d <= cap, "attempt {a}: {d:?}");
    }
}
