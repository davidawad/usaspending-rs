//! Recorded live responses (tests/fixtures/<group>.<name>.json, arrays trimmed to
//! 3 items, recorded 2026-12-12) decode into the generated typed responses.

use std::path::Path;

#[test]
fn every_fixture_decodes_into_its_typed_response() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut checked = 0;
    let mut failures = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let (group, name) = stem.split_once('.').expect("fixture name is <group>.<name>.json");
        let body = std::fs::read_to_string(&path).unwrap();
        match usaspending::generated::check_response(group, name, &body) {
            None => failures.push(format!("{stem}: no such endpoint")),
            Some(Err(e)) => failures.push(format!("{stem}: {e}")),
            Some(Ok(())) => checked += 1,
        }
    }
    assert!(
        failures.is_empty(),
        "{} fixtures failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(checked >= 140, "only {checked} fixtures");
}

#[test]
fn fixtures_cover_most_groups() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let groups: std::collections::BTreeSet<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().to_str()?.split('.').next().map(String::from))
        .collect();
    let missing: Vec<&&str> = usaspending::GROUPS.iter().filter(|g| !groups.contains(**g)).collect();
    // llm needs auth; federal_obligations and financial_balances are legacy
    // param-only endpoints the edge throttled during recording.
    assert!(missing.len() <= 3, "groups without fixtures: {missing:?}");
}

#[test]
fn award_search_fixture_reads_typed_fields() {
    let body = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/search.spending_by_award.json"),
    )
    .unwrap();
    let r: usaspending::generated::search::spending_by_award::Response = serde_json::from_str(&body).unwrap();
    let rows = r.results.expect("results");
    assert!(!rows.is_empty());
    assert!(rows[0].award_id.is_some() && rows[0].recipient_name.is_some());
    assert!(r.page_metadata.and_then(|m| m.has_next).is_some());
}
