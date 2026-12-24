//! Every vendored contract file has a wrapper, and the endpoint table is consistent.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use usaspending::{Status, ENDPOINTS};

fn contract_files(dir: &Path, root: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let p: PathBuf = entry.unwrap().path();
        if p.is_dir() {
            contract_files(&p, root, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            out.push(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}

fn contracts() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("contracts");
    let mut out = Vec::new();
    for v in ["v1", "v2"] {
        contract_files(&root.join(v), &root, &mut out);
    }
    out.sort();
    out
}

#[test]
fn every_contract_file_has_a_wrapper() {
    let files = contracts();
    assert!(
        files.len() >= 178,
        "expected the full contract set, found {}",
        files.len()
    );
    let covered: HashSet<&str> = ENDPOINTS.iter().filter_map(|e| e.contract).collect();
    let missing: Vec<&String> = files.iter().filter(|f| !covered.contains(f.as_str())).collect();
    assert!(missing.is_empty(), "contracts without a wrapper: {missing:?}");
    let stale: Vec<&&str> = covered.iter().filter(|c| !files.iter().any(|f| f == *c)).collect();
    assert!(stale.is_empty(), "wrappers pointing at missing contracts: {stale:?}");
}

#[test]
fn every_action_heading_has_a_wrapper() {
    // Each `[METHOD /path]` heading or bare `## GET`/`## POST` is one action.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("contracts");
    for f in contracts() {
        let text = std::fs::read_to_string(root.join(&f)).unwrap();
        let actions = text
            .lines()
            .filter(|l| l.starts_with('#'))
            .filter(|l| {
                let t = l.trim_start_matches('#').trim();
                ["GET", "POST", "PUT", "PATCH", "DELETE"]
                    .iter()
                    .any(|m| t == *m || t.contains(&format!("[{m}")))
            })
            .count();
        let wrappers = ENDPOINTS.iter().filter(|e| e.contract == Some(f.as_str())).count();
        assert!(
            wrappers >= actions.max(1),
            "{f}: {actions} actions, {wrappers} wrappers"
        );
    }
}

#[test]
fn endpoint_table_is_consistent() {
    let mut ids = BTreeSet::new();
    let mut routes = BTreeSet::new();
    for e in ENDPOINTS {
        assert!(ids.insert((e.group, e.name)), "duplicate name {}", e.id());
        assert!(
            routes.insert((e.method, e.path)),
            "duplicate route {} {}",
            e.method,
            e.path
        );
        let slashless = e.path == "/api/v2/search/spending_by_category";
        assert!(
            e.path.starts_with("/api/v") && (e.path.ends_with('/') || slashless),
            "{}",
            e.path
        );
        let placeholders: Vec<&str> = e
            .path
            .split('{')
            .skip(1)
            .map(|s| s.split('}').next().unwrap())
            .collect();
        assert_eq!(placeholders, e.path_params, "{}", e.path);
    }
    assert_eq!(ENDPOINTS.len(), 181);
}

#[test]
fn deprecated_and_unavailable_are_marked() {
    let status = |g: &str, n: &str| usaspending::endpoint::find(g, n).unwrap().status;
    assert_eq!(status("recipient", "duns_list"), Status::Deprecated);
    assert_eq!(
        status("search", "spending_by_category_recipient_duns"),
        Status::Deprecated
    );
    assert_eq!(status("autocomplete", "awarding_agency"), Status::Deprecated);
    assert_eq!(status("v1", "references_filter"), Status::Deprecated);
    assert_eq!(status("llm", "filter_search"), Status::Unavailable);
    assert_eq!(status("agency", "def_code"), Status::Unavailable);
    assert_eq!(
        status("federal_accounts", "available_program_activities"),
        Status::Unavailable
    );
    assert_eq!(status("search", "spending_by_award"), Status::Live);
}

#[test]
fn render_path_encodes_and_requires_params() {
    let e = usaspending::endpoint::find("agency", "treasury_account_object_class").unwrap();
    assert_eq!(
        e.render_path(|_| Some("075-X-0512 000")).unwrap(),
        "/api/v2/agency/treasury_account/075-X-0512%20000/object_class/"
    );
    assert!(e.render_path(|_| None).is_err());
}
