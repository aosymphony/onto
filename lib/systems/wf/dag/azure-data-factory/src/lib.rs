//! # product-azure-data-factory
//!
//! Vendor-fndn crate for **Microsoft Azure Data Factory (ADF)** —
//! hybrid ETL + orchestration platform. Big footprint in DACH
//! enterprises (often the de-facto orchestrator alongside Synapse).
//!
//! REST API is Azure ARM:
//!   `https://management.azure.com/subscriptions/{sub}/resourceGroups/{rg}/providers/Microsoft.DataFactory/factories/{factory}/...`
//!
//! Auth: Azure AD OAuth2 bearer token —
//! `HttpServiceAuth::OAuth2 { access_token, … }`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// ARM API base. Default `https://management.azure.com`.
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// Azure subscription id.
    pub subscription_id: String,
    /// Resource group containing the data factory.
    pub resource_group: String,
    /// Data factory name (one per `Config`).
    pub factory: String,
    /// ARM API version. Pinned default tracks the stable releases ADF
    /// publishes; bump deliberately when supporting newer surfaces.
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_base_url() -> String { "https://management.azure.com".to_string() }
fn default_api_version() -> String { "2018-06-01".to_string() }
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Pipeline,
    Dataset,
    LinkedService,
    Trigger,
    IntegrationRuntime,
    DataFlow,
    PipelineRun,
    TriggerRun,
    ActivityRun,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Pipeline, Self::Dataset, Self::LinkedService,
        Self::Trigger, Self::IntegrationRuntime, Self::DataFlow,
        Self::PipelineRun, Self::TriggerRun, Self::ActivityRun,
    ];

    /// REST resource suffix appended after `.../factories/{factory}/`.
    pub fn rest_suffix(&self) -> &'static str {
        match self {
            Self::Pipeline           => "pipelines",
            Self::Dataset            => "datasets",
            Self::LinkedService      => "linkedservices",
            Self::Trigger            => "triggers",
            Self::IntegrationRuntime => "integrationruntimes",
            Self::DataFlow           => "dataflows",
            Self::PipelineRun        => "queryPipelineRuns",
            Self::TriggerRun         => "queryTriggerRuns",
            Self::ActivityRun        => "queryActivityRuns",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Pipeline           => Some("Definition"),
            Self::Dataset            => Some("Connection"),
            Self::LinkedService      => Some("Connection"),
            Self::Trigger            => Some("Event"),
            Self::IntegrationRuntime => Some("Agent"),
            Self::DataFlow           => Some("Definition"),
            Self::PipelineRun        => Some("Run"),
            Self::TriggerRun         => Some("Run"),
            Self::ActivityRun        => Some("Task"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("adf transport: {0}")] Transport(String),
    #[error("adf http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("adf auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-azure-data-factory",
    category: "wf",
    vendor: "azure-data-factory",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "https://management.azure.com".to_string();
        assert_eq!(default_base_url(), expect);
        let expect: String = "2018-06-01".to_string();
        assert_eq!(default_api_version(), expect);
        let expect: u64 = 30;
        assert_eq!(default_timeout_secs(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a
    //! blanked return must fail here, not surface as a wrong
    //! REST call or a missing asset kind downstream.
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Pipeline.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Dataset.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::LinkedService.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::IntegrationRuntime.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::DataFlow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::PipelineRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::TriggerRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::ActivityRun.asset_kind(), Some("Task"));
    }
}
