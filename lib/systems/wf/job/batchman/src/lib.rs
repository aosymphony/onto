//! # ontos-wf-job-batchman
//!
//! Product-fndn crate for **HONICO BatchMan** — SAP-native workload
//! automation by HONICO Systems (Hamburg): an ABAP add-on in the SAP
//! namespace `/BTCMAN/` running inside the ABAP stack of SAP ECC, S/4HANA
//! or RISE. Stonebranch acquired HONICO (announced 2025-09-10) and means to
//! integrate BatchMan into Stonebranch UAC; BatchMan stays a product of its
//! own (UAC: `ontos-wf-job-stonebranch`).
//!
//! Its objects: JOBS (SAP background jobs with steps — ABAP programs with
//! variants, external commands, scripts), NETS (jobs and child nets with
//! predecessors, start conditions, recovery jobs), calendars, resource
//! allocations, variables passed between the jobs of a net.
//!
//! HOW IT IS REACHED. The one documented interface is report
//! [`EXPORT_REPORT`] (`/BTCMAN/M_EXG`, BatchMan ≥ 5.1.4): it exports and
//! imports the master data of jobs and nets as an Excel workbook — the
//! form the fleet reads and writes ([`Config::export_file`]; the workbook's
//! sheet layout is ASSUMED, see `trfm_lib_wf_native::batchman::LAYOUT_UNVERIFIED`
//! in ao-trfm). BatchMan has no public remote API: live access is RFC into
//! the ABAP system ([`Config::ashost`] …), and the `/BTCMAN/` tables and
//! function modules it would read are not public — no discoverer or
//! emitter of the fleet calls them.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The report that exports and imports the master data (documented).
pub const EXPORT_REPORT: &str = "/BTCMAN/M_EXG";

/// How the SAP system is logged on to over RFC (not used by the fleet
/// yet — see the crate docs).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Auth {
    /// An SAP user with its password.
    Password { user: String, password: String },
    /// Secure Network Communications (the partner's SNC name).
    Snc { partner_name: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// The `/BTCMAN/M_EXG` export workbook (.xlsx) to read — the
    /// documented interface.
    #[serde(default)]
    pub export_file: Option<String>,
    /// SAP application server host (RFC) — live access, not wired.
    #[serde(default)]
    pub ashost: Option<String>,
    /// SAP system number (two digits).
    #[serde(default)]
    pub sysnr: Option<String>,
    /// SAP client (three digits).
    #[serde(default)]
    pub client: Option<String>,
    /// The RFC logon.
    #[serde(default)]
    pub auth: Option<Auth>,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Net,
    NetElement,
    Job,
    Step,
    Calendar,
    Variable,
    Resource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Net, Self::NetElement, Self::Job, Self::Step,
        Self::Calendar, Self::Variable, Self::Resource,
    ];

    /// The sheet of the `/BTCMAN/M_EXG` workbook the objects are in —
    /// ASSUMED (the export layout is not public).
    pub fn export_sheet_unverified(&self) -> &'static str {
        match self {
            Self::Net        => "NETS",
            Self::NetElement => "NET_ELEMENTS",
            Self::Job        => "JOBS",
            Self::Step       => "STEPS",
            Self::Calendar   => "CALENDARS",
            Self::Variable   => "VARIABLES",
            Self::Resource   => "RESOURCES",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Net                   => Some("Definition"),
            Self::Job                   => Some("Task"),
            Self::Calendar              => Some("Calendar"),
            Self::Resource              => Some("Resource"),
            Self::Variable              => Some("Variable"),
            Self::NetElement | Self::Step => None,
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("batchman export: {0}")] Export(String),
    #[error("batchman live access is not wired: {0}")] NotWired(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-batchman",
    category: "wf",
    vendor: "batchman",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod mapping_pins {
    use super::*;
    #[test]
    fn tables_are_exact() {
        let sheets: Vec<_> = ObjectType::ALL.iter().map(|o| o.export_sheet_unverified()).collect();
        assert_eq!(sheets, ["NETS", "NET_ELEMENTS", "JOBS", "STEPS", "CALENDARS", "VARIABLES", "RESOURCES"]);
        assert_eq!(ObjectType::Net.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Step.asset_kind(), None);
        assert_eq!(EXPORT_REPORT, "/BTCMAN/M_EXG");
    }

    #[test]
    fn a_config_with_only_the_export_file_reads() {
        let c: Config = serde_json::from_str(r#"{"export_file": "nets.xlsx"}"#).unwrap();
        assert_eq!(c.export_file.as_deref(), Some("nets.xlsx"));
        assert!(c.ashost.is_none() && c.include_object_types.is_empty());
    }
}
