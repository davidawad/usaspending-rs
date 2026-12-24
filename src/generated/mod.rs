//! Generated endpoint groups. Regenerate with `just gen`.

pub mod agency;
pub mod autocomplete;
pub mod award_spending;
pub mod awards;
pub mod budget_functions;
pub mod bulk_download;
pub mod disaster;
pub mod download;
pub mod federal_accounts;
pub mod federal_obligations;
pub mod financial_balances;
pub mod financial_spending;
pub mod idvs;
pub mod llm;
pub mod recipient;
pub mod references;
pub mod reporting;
pub mod search;
pub mod spec;
pub mod spending;
pub mod subawards;
pub mod transactions;
pub mod v1;

/// Decode `body` as the typed response of endpoint `group name`.
/// Returns `None` for an unknown endpoint. Used by the fixture tests;
/// also handy to check whether a live response still matches the contract.
pub fn check_response(group: &str, name: &str, body: &str) -> Option<serde_json::Result<()>> {
    let r = match (group, name) {
        ("agency", "awards") => serde_json::from_str::<agency::awards::Response>(body).map(drop),
        ("agency", "awards_count") => serde_json::from_str::<agency::awards_count::Response>(body).map(drop),
        ("agency", "awards_new_count") => serde_json::from_str::<agency::awards_new_count::Response>(body).map(drop),
        ("agency", "budget_function") => serde_json::from_str::<agency::budget_function::Response>(body).map(drop),
        ("agency", "budget_function_count") => {
            serde_json::from_str::<agency::budget_function_count::Response>(body).map(drop)
        }
        ("agency", "budgetary_resources") => {
            serde_json::from_str::<agency::budgetary_resources::Response>(body).map(drop)
        }
        ("agency", "def_code") => serde_json::from_str::<agency::def_code::Response>(body).map(drop),
        ("agency", "federal_account") => serde_json::from_str::<agency::federal_account::Response>(body).map(drop),
        ("agency", "federal_account_count") => {
            serde_json::from_str::<agency::federal_account_count::Response>(body).map(drop)
        }
        ("agency", "object_class") => serde_json::from_str::<agency::object_class::Response>(body).map(drop),
        ("agency", "object_class_count") => {
            serde_json::from_str::<agency::object_class_count::Response>(body).map(drop)
        }
        ("agency", "obligations_by_award_category") => {
            serde_json::from_str::<agency::obligations_by_award_category::Response>(body).map(drop)
        }
        ("agency", "overview") => serde_json::from_str::<agency::overview::Response>(body).map(drop),
        ("agency", "program_activity") => serde_json::from_str::<agency::program_activity::Response>(body).map(drop),
        ("agency", "program_activity_count") => {
            serde_json::from_str::<agency::program_activity_count::Response>(body).map(drop)
        }
        ("agency", "sub_agency") => serde_json::from_str::<agency::sub_agency::Response>(body).map(drop),
        ("agency", "sub_agency_count") => serde_json::from_str::<agency::sub_agency_count::Response>(body).map(drop),
        ("agency", "sub_components") => serde_json::from_str::<agency::sub_components::Response>(body).map(drop),
        ("agency", "sub_components_by_toptier_code_bureau_slug") => {
            serde_json::from_str::<agency::sub_components_by_toptier_code_bureau_slug::Response>(body).map(drop)
        }
        ("agency", "treasury_account_object_class") => {
            serde_json::from_str::<agency::treasury_account_object_class::Response>(body).map(drop)
        }
        ("agency", "treasury_account_program_activity") => {
            serde_json::from_str::<agency::treasury_account_program_activity::Response>(body).map(drop)
        }
        ("autocomplete", "accounts_a") => serde_json::from_str::<autocomplete::accounts_a::Response>(body).map(drop),
        ("autocomplete", "accounts_aid") => {
            serde_json::from_str::<autocomplete::accounts_aid::Response>(body).map(drop)
        }
        ("autocomplete", "accounts_ata") => {
            serde_json::from_str::<autocomplete::accounts_ata::Response>(body).map(drop)
        }
        ("autocomplete", "accounts_bpoa") => {
            serde_json::from_str::<autocomplete::accounts_bpoa::Response>(body).map(drop)
        }
        ("autocomplete", "accounts_epoa") => {
            serde_json::from_str::<autocomplete::accounts_epoa::Response>(body).map(drop)
        }
        ("autocomplete", "accounts_main") => {
            serde_json::from_str::<autocomplete::accounts_main::Response>(body).map(drop)
        }
        ("autocomplete", "accounts_sub") => {
            serde_json::from_str::<autocomplete::accounts_sub::Response>(body).map(drop)
        }
        ("autocomplete", "awarding_agency") => {
            serde_json::from_str::<autocomplete::awarding_agency::Response>(body).map(drop)
        }
        ("autocomplete", "awarding_agency_office") => {
            serde_json::from_str::<autocomplete::awarding_agency_office::Response>(body).map(drop)
        }
        ("autocomplete", "cfda") => serde_json::from_str::<autocomplete::cfda::Response>(body).map(drop),
        ("autocomplete", "city") => serde_json::from_str::<autocomplete::city::Response>(body).map(drop),
        ("autocomplete", "funding_agency") => {
            serde_json::from_str::<autocomplete::funding_agency::Response>(body).map(drop)
        }
        ("autocomplete", "funding_agency_office") => {
            serde_json::from_str::<autocomplete::funding_agency_office::Response>(body).map(drop)
        }
        ("autocomplete", "glossary") => serde_json::from_str::<autocomplete::glossary::Response>(body).map(drop),
        ("autocomplete", "location") => serde_json::from_str::<autocomplete::location::Response>(body).map(drop),
        ("autocomplete", "naics") => serde_json::from_str::<autocomplete::naics::Response>(body).map(drop),
        ("autocomplete", "program_activity") => {
            serde_json::from_str::<autocomplete::program_activity::Response>(body).map(drop)
        }
        ("autocomplete", "psc") => serde_json::from_str::<autocomplete::psc::Response>(body).map(drop),
        ("autocomplete", "recipient") => serde_json::from_str::<autocomplete::recipient::Response>(body).map(drop),
        ("award_spending", "recipient") => serde_json::from_str::<award_spending::recipient::Response>(body).map(drop),
        ("awards", "accounts") => serde_json::from_str::<awards::accounts::Response>(body).map(drop),
        ("awards", "award") => serde_json::from_str::<awards::award::Response>(body).map(drop),
        ("awards", "count_federal_account") => {
            serde_json::from_str::<awards::count_federal_account::Response>(body).map(drop)
        }
        ("awards", "count_subaward") => serde_json::from_str::<awards::count_subaward::Response>(body).map(drop),
        ("awards", "count_transaction") => serde_json::from_str::<awards::count_transaction::Response>(body).map(drop),
        ("awards", "funding") => serde_json::from_str::<awards::funding::Response>(body).map(drop),
        ("awards", "funding_rollup") => serde_json::from_str::<awards::funding_rollup::Response>(body).map(drop),
        ("awards", "last_updated") => serde_json::from_str::<awards::last_updated::Response>(body).map(drop),
        ("budget_functions", "list_budget_functions") => {
            serde_json::from_str::<budget_functions::list_budget_functions::Response>(body).map(drop)
        }
        ("budget_functions", "list_budget_subfunctions") => {
            serde_json::from_str::<budget_functions::list_budget_subfunctions::Response>(body).map(drop)
        }
        ("bulk_download", "awards") => serde_json::from_str::<bulk_download::awards::Response>(body).map(drop),
        ("bulk_download", "list_agencies") => {
            serde_json::from_str::<bulk_download::list_agencies::Response>(body).map(drop)
        }
        ("bulk_download", "list_database_download_files") => {
            serde_json::from_str::<bulk_download::list_database_download_files::Response>(body).map(drop)
        }
        ("bulk_download", "list_monthly_files") => {
            serde_json::from_str::<bulk_download::list_monthly_files::Response>(body).map(drop)
        }
        ("bulk_download", "list_unlinked_awards_files") => {
            serde_json::from_str::<bulk_download::list_unlinked_awards_files::Response>(body).map(drop)
        }
        ("bulk_download", "status") => serde_json::from_str::<bulk_download::status::Response>(body).map(drop),
        ("disaster", "agency_count") => serde_json::from_str::<disaster::agency_count::Response>(body).map(drop),
        ("disaster", "agency_loans") => serde_json::from_str::<disaster::agency_loans::Response>(body).map(drop),
        ("disaster", "agency_spending") => serde_json::from_str::<disaster::agency_spending::Response>(body).map(drop),
        ("disaster", "award_amount") => serde_json::from_str::<disaster::award_amount::Response>(body).map(drop),
        ("disaster", "award_count") => serde_json::from_str::<disaster::award_count::Response>(body).map(drop),
        ("disaster", "cfda_count") => serde_json::from_str::<disaster::cfda_count::Response>(body).map(drop),
        ("disaster", "cfda_loans") => serde_json::from_str::<disaster::cfda_loans::Response>(body).map(drop),
        ("disaster", "cfda_spending") => serde_json::from_str::<disaster::cfda_spending::Response>(body).map(drop),
        ("disaster", "def_code_count") => serde_json::from_str::<disaster::def_code_count::Response>(body).map(drop),
        ("disaster", "federal_account_count") => {
            serde_json::from_str::<disaster::federal_account_count::Response>(body).map(drop)
        }
        ("disaster", "federal_account_loans") => {
            serde_json::from_str::<disaster::federal_account_loans::Response>(body).map(drop)
        }
        ("disaster", "federal_account_spending") => {
            serde_json::from_str::<disaster::federal_account_spending::Response>(body).map(drop)
        }
        ("disaster", "object_class_count") => {
            serde_json::from_str::<disaster::object_class_count::Response>(body).map(drop)
        }
        ("disaster", "object_class_loans") => {
            serde_json::from_str::<disaster::object_class_loans::Response>(body).map(drop)
        }
        ("disaster", "object_class_spending") => {
            serde_json::from_str::<disaster::object_class_spending::Response>(body).map(drop)
        }
        ("disaster", "overview") => serde_json::from_str::<disaster::overview::Response>(body).map(drop),
        ("disaster", "recipient_count") => serde_json::from_str::<disaster::recipient_count::Response>(body).map(drop),
        ("disaster", "recipient_loans") => serde_json::from_str::<disaster::recipient_loans::Response>(body).map(drop),
        ("disaster", "recipient_spending") => {
            serde_json::from_str::<disaster::recipient_spending::Response>(body).map(drop)
        }
        ("disaster", "spending_by_geography") => {
            serde_json::from_str::<disaster::spending_by_geography::Response>(body).map(drop)
        }
        ("download", "accounts") => serde_json::from_str::<download::accounts::Response>(body).map(drop),
        ("download", "assistance") => serde_json::from_str::<download::assistance::Response>(body).map(drop),
        ("download", "awards") => serde_json::from_str::<download::awards::Response>(body).map(drop),
        ("download", "contract") => serde_json::from_str::<download::contract::Response>(body).map(drop),
        ("download", "count") => serde_json::from_str::<download::count::Response>(body).map(drop),
        ("download", "disaster") => serde_json::from_str::<download::disaster::Response>(body).map(drop),
        ("download", "disaster_recipients") => {
            serde_json::from_str::<download::disaster_recipients::Response>(body).map(drop)
        }
        ("download", "idv") => serde_json::from_str::<download::idv::Response>(body).map(drop),
        ("download", "search") => serde_json::from_str::<download::search::Response>(body).map(drop),
        ("download", "status") => serde_json::from_str::<download::status::Response>(body).map(drop),
        ("download", "transactions") => serde_json::from_str::<download::transactions::Response>(body).map(drop),
        ("federal_accounts", "account") => serde_json::from_str::<federal_accounts::account::Response>(body).map(drop),
        ("federal_accounts", "available_object_classes") => {
            serde_json::from_str::<federal_accounts::available_object_classes::Response>(body).map(drop)
        }
        ("federal_accounts", "available_program_activities") => {
            serde_json::from_str::<federal_accounts::available_program_activities::Response>(body).map(drop)
        }
        ("federal_accounts", "fiscal_year_snapshot") => {
            serde_json::from_str::<federal_accounts::fiscal_year_snapshot::Response>(body).map(drop)
        }
        ("federal_accounts", "fiscal_year_snapshot_by_federal_account_id_fiscal_year") => serde_json::from_str::<
            federal_accounts::fiscal_year_snapshot_by_federal_account_id_fiscal_year::Response,
        >(body)
        .map(drop),
        ("federal_accounts", "list") => serde_json::from_str::<federal_accounts::list::Response>(body).map(drop),
        ("federal_accounts", "object_classes_total") => {
            serde_json::from_str::<federal_accounts::object_classes_total::Response>(body).map(drop)
        }
        ("federal_accounts", "program_activities") => {
            serde_json::from_str::<federal_accounts::program_activities::Response>(body).map(drop)
        }
        ("federal_accounts", "program_activities_total") => {
            serde_json::from_str::<federal_accounts::program_activities_total::Response>(body).map(drop)
        }
        ("federal_obligations", "list") => serde_json::from_str::<federal_obligations::list::Response>(body).map(drop),
        ("financial_balances", "agencies") => {
            serde_json::from_str::<financial_balances::agencies::Response>(body).map(drop)
        }
        ("financial_spending", "major_object_class") => {
            serde_json::from_str::<financial_spending::major_object_class::Response>(body).map(drop)
        }
        ("financial_spending", "object_class") => {
            serde_json::from_str::<financial_spending::object_class::Response>(body).map(drop)
        }
        ("idvs", "accounts") => serde_json::from_str::<idvs::accounts::Response>(body).map(drop),
        ("idvs", "activity") => serde_json::from_str::<idvs::activity::Response>(body).map(drop),
        ("idvs", "amounts") => serde_json::from_str::<idvs::amounts::Response>(body).map(drop),
        ("idvs", "awards") => serde_json::from_str::<idvs::awards::Response>(body).map(drop),
        ("idvs", "count_federal_account") => {
            serde_json::from_str::<idvs::count_federal_account::Response>(body).map(drop)
        }
        ("idvs", "funding") => serde_json::from_str::<idvs::funding::Response>(body).map(drop),
        ("idvs", "funding_rollup") => serde_json::from_str::<idvs::funding_rollup::Response>(body).map(drop),
        ("llm", "filter_search") => serde_json::from_str::<llm::filter_search::Response>(body).map(drop),
        ("recipient", "children") => serde_json::from_str::<recipient::children::Response>(body).map(drop),
        ("recipient", "count") => serde_json::from_str::<recipient::count::Response>(body).map(drop),
        ("recipient", "duns_list") => serde_json::from_str::<recipient::duns_list::Response>(body).map(drop),
        ("recipient", "duns_overview") => serde_json::from_str::<recipient::duns_overview::Response>(body).map(drop),
        ("recipient", "list") => serde_json::from_str::<recipient::list::Response>(body).map(drop),
        ("recipient", "overview") => serde_json::from_str::<recipient::overview::Response>(body).map(drop),
        ("recipient", "state") => serde_json::from_str::<recipient::state::Response>(body).map(drop),
        ("recipient", "state_awards") => serde_json::from_str::<recipient::state_awards::Response>(body).map(drop),
        ("recipient", "state_by_fips") => serde_json::from_str::<recipient::state_by_fips::Response>(body).map(drop),
        ("references", "agency") => serde_json::from_str::<references::agency::Response>(body).map(drop),
        ("references", "assistance_listing") => {
            serde_json::from_str::<references::assistance_listing::Response>(body).map(drop)
        }
        ("references", "assistance_listing_by_code") => {
            serde_json::from_str::<references::assistance_listing_by_code::Response>(body).map(drop)
        }
        ("references", "award_types") => serde_json::from_str::<references::award_types::Response>(body).map(drop),
        ("references", "cfda_totals") => serde_json::from_str::<references::cfda_totals::Response>(body).map(drop),
        ("references", "cfda_totals_by_cfda") => {
            serde_json::from_str::<references::cfda_totals_by_cfda::Response>(body).map(drop)
        }
        ("references", "countries") => serde_json::from_str::<references::countries::Response>(body).map(drop),
        ("references", "data_dictionary") => {
            serde_json::from_str::<references::data_dictionary::Response>(body).map(drop)
        }
        ("references", "def_codes") => serde_json::from_str::<references::def_codes::Response>(body).map(drop),
        ("references", "filter") => serde_json::from_str::<references::filter::Response>(body).map(drop),
        ("references", "filter_tree_psc") => {
            serde_json::from_str::<references::filter_tree_psc::Response>(body).map(drop)
        }
        ("references", "filter_tree_psc_by_group") => {
            serde_json::from_str::<references::filter_tree_psc_by_group::Response>(body).map(drop)
        }
        ("references", "filter_tree_psc_by_group_psc") => {
            serde_json::from_str::<references::filter_tree_psc_by_group_psc::Response>(body).map(drop)
        }
        ("references", "filter_tree_psc_by_group_psc_psc2") => {
            serde_json::from_str::<references::filter_tree_psc_by_group_psc_psc2::Response>(body).map(drop)
        }
        ("references", "filter_tree_tas") => {
            serde_json::from_str::<references::filter_tree_tas::Response>(body).map(drop)
        }
        ("references", "filter_tree_tas_by_agency") => {
            serde_json::from_str::<references::filter_tree_tas_by_agency::Response>(body).map(drop)
        }
        ("references", "filter_tree_tas_by_agency_federal_account") => {
            serde_json::from_str::<references::filter_tree_tas_by_agency_federal_account::Response>(body).map(drop)
        }
        ("references", "glossary") => serde_json::from_str::<references::glossary::Response>(body).map(drop),
        ("references", "hash") => serde_json::from_str::<references::hash::Response>(body).map(drop),
        ("references", "naics") => serde_json::from_str::<references::naics::Response>(body).map(drop),
        ("references", "naics_by_code") => serde_json::from_str::<references::naics_by_code::Response>(body).map(drop),
        ("references", "states") => serde_json::from_str::<references::states::Response>(body).map(drop),
        ("references", "submission_periods") => {
            serde_json::from_str::<references::submission_periods::Response>(body).map(drop)
        }
        ("references", "toptier_agencies") => {
            serde_json::from_str::<references::toptier_agencies::Response>(body).map(drop)
        }
        ("references", "total_budgetary_resources") => {
            serde_json::from_str::<references::total_budgetary_resources::Response>(body).map(drop)
        }
        ("reporting", "agencies_differences") => {
            serde_json::from_str::<reporting::agencies_differences::Response>(body).map(drop)
        }
        ("reporting", "agencies_discrepancies") => {
            serde_json::from_str::<reporting::agencies_discrepancies::Response>(body).map(drop)
        }
        ("reporting", "agencies_overview") => {
            serde_json::from_str::<reporting::agencies_overview::Response>(body).map(drop)
        }
        ("reporting", "agencies_overview_by_toptier_code") => {
            serde_json::from_str::<reporting::agencies_overview_by_toptier_code::Response>(body).map(drop)
        }
        ("reporting", "agencies_publish_dates") => {
            serde_json::from_str::<reporting::agencies_publish_dates::Response>(body).map(drop)
        }
        ("reporting", "agencies_submission_history") => {
            serde_json::from_str::<reporting::agencies_submission_history::Response>(body).map(drop)
        }
        ("reporting", "agencies_unlinked_awards") => {
            serde_json::from_str::<reporting::agencies_unlinked_awards::Response>(body).map(drop)
        }
        ("search", "new_awards_over_time") => {
            serde_json::from_str::<search::new_awards_over_time::Response>(body).map(drop)
        }
        ("search", "spending_by_award") => serde_json::from_str::<search::spending_by_award::Response>(body).map(drop),
        ("search", "spending_by_award_count") => {
            serde_json::from_str::<search::spending_by_award_count::Response>(body).map(drop)
        }
        ("search", "spending_by_category") => {
            serde_json::from_str::<search::spending_by_category::Response>(body).map(drop)
        }
        ("search", "spending_by_category_awarding_agency") => {
            serde_json::from_str::<search::spending_by_category_awarding_agency::Response>(body).map(drop)
        }
        ("search", "spending_by_category_awarding_subagency") => {
            serde_json::from_str::<search::spending_by_category_awarding_subagency::Response>(body).map(drop)
        }
        ("search", "spending_by_category_cfda") => {
            serde_json::from_str::<search::spending_by_category_cfda::Response>(body).map(drop)
        }
        ("search", "spending_by_category_country") => {
            serde_json::from_str::<search::spending_by_category_country::Response>(body).map(drop)
        }
        ("search", "spending_by_category_county") => {
            serde_json::from_str::<search::spending_by_category_county::Response>(body).map(drop)
        }
        ("search", "spending_by_category_defc") => {
            serde_json::from_str::<search::spending_by_category_defc::Response>(body).map(drop)
        }
        ("search", "spending_by_category_district") => {
            serde_json::from_str::<search::spending_by_category_district::Response>(body).map(drop)
        }
        ("search", "spending_by_category_federal_account") => {
            serde_json::from_str::<search::spending_by_category_federal_account::Response>(body).map(drop)
        }
        ("search", "spending_by_category_funding_agency") => {
            serde_json::from_str::<search::spending_by_category_funding_agency::Response>(body).map(drop)
        }
        ("search", "spending_by_category_funding_subagency") => {
            serde_json::from_str::<search::spending_by_category_funding_subagency::Response>(body).map(drop)
        }
        ("search", "spending_by_category_naics") => {
            serde_json::from_str::<search::spending_by_category_naics::Response>(body).map(drop)
        }
        ("search", "spending_by_category_psc") => {
            serde_json::from_str::<search::spending_by_category_psc::Response>(body).map(drop)
        }
        ("search", "spending_by_category_recipient") => {
            serde_json::from_str::<search::spending_by_category_recipient::Response>(body).map(drop)
        }
        ("search", "spending_by_category_recipient_duns") => {
            serde_json::from_str::<search::spending_by_category_recipient_duns::Response>(body).map(drop)
        }
        ("search", "spending_by_category_state_territory") => {
            serde_json::from_str::<search::spending_by_category_state_territory::Response>(body).map(drop)
        }
        ("search", "spending_by_geography") => {
            serde_json::from_str::<search::spending_by_geography::Response>(body).map(drop)
        }
        ("search", "spending_by_subaward_grouped") => {
            serde_json::from_str::<search::spending_by_subaward_grouped::Response>(body).map(drop)
        }
        ("search", "spending_by_transaction") => {
            serde_json::from_str::<search::spending_by_transaction::Response>(body).map(drop)
        }
        ("search", "spending_by_transaction_count") => {
            serde_json::from_str::<search::spending_by_transaction_count::Response>(body).map(drop)
        }
        ("search", "spending_by_transaction_grouped") => {
            serde_json::from_str::<search::spending_by_transaction_grouped::Response>(body).map(drop)
        }
        ("search", "spending_over_time") => {
            serde_json::from_str::<search::spending_over_time::Response>(body).map(drop)
        }
        ("search", "transaction_spending_summary") => {
            serde_json::from_str::<search::transaction_spending_summary::Response>(body).map(drop)
        }
        ("spending", "explorer") => serde_json::from_str::<spending::explorer::Response>(body).map(drop),
        ("subawards", "list") => serde_json::from_str::<subawards::list::Response>(body).map(drop),
        ("transactions", "list") => serde_json::from_str::<transactions::list::Response>(body).map(drop),
        ("v1", "references_filter") => serde_json::from_str::<v1::references_filter::Response>(body).map(drop),
        ("v1", "references_hash") => serde_json::from_str::<v1::references_hash::Response>(body).map(drop),
        _ => return None,
    };
    Some(r)
}

use crate::client::Client;

impl Client {
    /// `agency` endpoints.
    pub fn agency(&self) -> agency::AgencyApi<'_> {
        agency::AgencyApi { client: self }
    }
    /// `autocomplete` endpoints.
    pub fn autocomplete(&self) -> autocomplete::AutocompleteApi<'_> {
        autocomplete::AutocompleteApi { client: self }
    }
    /// `award_spending` endpoints.
    pub fn award_spending(&self) -> award_spending::AwardSpendingApi<'_> {
        award_spending::AwardSpendingApi { client: self }
    }
    /// `awards` endpoints.
    pub fn awards(&self) -> awards::AwardsApi<'_> {
        awards::AwardsApi { client: self }
    }
    /// `budget_functions` endpoints.
    pub fn budget_functions(&self) -> budget_functions::BudgetFunctionsApi<'_> {
        budget_functions::BudgetFunctionsApi { client: self }
    }
    /// `bulk_download` endpoints.
    pub fn bulk_download(&self) -> bulk_download::BulkDownloadApi<'_> {
        bulk_download::BulkDownloadApi { client: self }
    }
    /// `disaster` endpoints.
    pub fn disaster(&self) -> disaster::DisasterApi<'_> {
        disaster::DisasterApi { client: self }
    }
    /// `download` endpoints.
    pub fn download(&self) -> download::DownloadApi<'_> {
        download::DownloadApi { client: self }
    }
    /// `federal_accounts` endpoints.
    pub fn federal_accounts(&self) -> federal_accounts::FederalAccountsApi<'_> {
        federal_accounts::FederalAccountsApi { client: self }
    }
    /// `federal_obligations` endpoints.
    pub fn federal_obligations(&self) -> federal_obligations::FederalObligationsApi<'_> {
        federal_obligations::FederalObligationsApi { client: self }
    }
    /// `financial_balances` endpoints.
    pub fn financial_balances(&self) -> financial_balances::FinancialBalancesApi<'_> {
        financial_balances::FinancialBalancesApi { client: self }
    }
    /// `financial_spending` endpoints.
    pub fn financial_spending(&self) -> financial_spending::FinancialSpendingApi<'_> {
        financial_spending::FinancialSpendingApi { client: self }
    }
    /// `idvs` endpoints.
    pub fn idvs(&self) -> idvs::IdvsApi<'_> {
        idvs::IdvsApi { client: self }
    }
    /// `llm` endpoints.
    pub fn llm(&self) -> llm::LlmApi<'_> {
        llm::LlmApi { client: self }
    }
    /// `recipient` endpoints.
    pub fn recipient(&self) -> recipient::RecipientApi<'_> {
        recipient::RecipientApi { client: self }
    }
    /// `references` endpoints.
    pub fn references(&self) -> references::ReferencesApi<'_> {
        references::ReferencesApi { client: self }
    }
    /// `reporting` endpoints.
    pub fn reporting(&self) -> reporting::ReportingApi<'_> {
        reporting::ReportingApi { client: self }
    }
    /// `search` endpoints.
    pub fn search(&self) -> search::SearchApi<'_> {
        search::SearchApi { client: self }
    }
    /// `spending` endpoints.
    pub fn spending(&self) -> spending::SpendingApi<'_> {
        spending::SpendingApi { client: self }
    }
    /// `subawards` endpoints.
    pub fn subawards(&self) -> subawards::SubawardsApi<'_> {
        subawards::SubawardsApi { client: self }
    }
    /// `transactions` endpoints.
    pub fn transactions(&self) -> transactions::TransactionsApi<'_> {
        transactions::TransactionsApi { client: self }
    }
    /// `v1` endpoints.
    pub fn v1(&self) -> v1::V1Api<'_> {
        v1::V1Api { client: self }
    }
}

/// Names of the generated groups, in order.
pub const GROUPS: &[&str] = &[
    "agency",
    "autocomplete",
    "award_spending",
    "awards",
    "budget_functions",
    "bulk_download",
    "disaster",
    "download",
    "federal_accounts",
    "federal_obligations",
    "financial_balances",
    "financial_spending",
    "idvs",
    "llm",
    "recipient",
    "references",
    "reporting",
    "search",
    "spending",
    "subawards",
    "transactions",
    "v1",
];
