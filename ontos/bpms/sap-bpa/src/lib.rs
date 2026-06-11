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

pub use fndn_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
