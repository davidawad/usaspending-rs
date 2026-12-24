//! Award type codes accepted by `filters.award_type_codes`
//! (see `GET /api/v2/references/award_types/`).

/// Contracts: BPA call, purchase order, delivery order, definitive contract.
pub const CONTRACTS: &[&str] = &["A", "B", "C", "D"];
/// Contract IDVs (GWAC, IDC, FSS, BOA, BPA, ...).
pub const IDVS: &[&str] = &[
    "IDV_A", "IDV_B", "IDV_B_A", "IDV_B_B", "IDV_B_C", "IDV_C", "IDV_D", "IDV_E",
];
/// Grants: block, formula, project, cooperative agreement.
pub const GRANTS: &[&str] = &["02", "03", "04", "05"];
/// Direct payments (specified use, unrestricted use).
pub const DIRECT_PAYMENTS: &[&str] = &["06", "10"];
/// Loans (direct and guaranteed/insured).
pub const LOANS: &[&str] = &["07", "08"];
/// Other financial assistance (insurance, other, unknown).
pub const OTHER: &[&str] = &["09", "11", "-1"];
/// Award search rejects mixing groups; these are the groups in order.
pub const GROUPS: &[(&str, &[&str])] = &[
    ("contracts", CONTRACTS),
    ("idvs", IDVS),
    ("grants", GRANTS),
    ("direct_payments", DIRECT_PAYMENTS),
    ("loans", LOANS),
    ("other", OTHER),
];

/// Earliest action date award search accepts.
pub const EARLIEST_SEARCH_DATE: &str = "2007-10-01";
