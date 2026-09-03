//! # product-sap-bpa
//!
//! Vendor: SAP. SAP Build Process Automation is the modern unified
//! successor to SAP Workflow Management + SAP Intelligent RPA on
//! SAP BTP. DACH-critical (de-facto BPM in many German enterprises
//! that already run S/4HANA).
//!
//! REST API: OData v4 + REST mix at the BPA service URL provisioned
//! per BTP subaccount, typically
//! `https://api.<region>.cf.<landscape>.hana.ondemand.com/process-automation/...`.
//! Auth: SAP BTP OAuth2 (`HttpServiceAuth::OAuth2` with `access_token`
//! pre-fetched from the BTP UAA `/oauth/token` endpoint).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// SAP BPA service URL — provisioned per BTP subaccount.
    pub base_url: String,
    /// SAP BTP subaccount id.
    #[serde(default)]
    pub subaccount: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Process definition (a BPMN model deployed to the engine).
    Process,
    /// Process instance (running case).
    ProcessInstance,
    /// User task assigned by a process.
    Task,
    /// Form attached to a user task.
    Form,
    /// Decision (DMN) bound into a process.
    Decision,
    /// Automation (the SAP iRPA component embedded in BPA).
    Automation,
    /// Trigger (event-based or scheduled).
    Trigger,
    /// Action project (reusable workflow component).
    ActionProject,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Process, Self::ProcessInstance, Self::Task,
        Self::Form, Self::Decision, Self::Automation,
        Self::Trigger, Self::ActionProject,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Process         => Some("Definition"),
            Self::ProcessInstance => Some("Run"),
            Self::Task            => Some("Task"),
            Self::Form            => Some("Task"),
            Self::Decision        => Some("Definition"),
            Self::Automation      => Some("Definition"),
            Self::Trigger         => Some("Event"),
            Self::ActionProject   => Some("Definition"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")] Transport(String),
    #[error("http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("auth: {0}")] Auth(String),
    #[error("schema: {0}")] Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-bpms-sap-bpa",
    category: "bpms",
    vendor: "sap-bpa",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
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
        assert_eq!(ObjectType::Process.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::ProcessInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Form.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Decision.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Automation.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::ActionProject.asset_kind(), Some("Definition"));
    }
}
