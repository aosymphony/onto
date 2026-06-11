//! # product-stonebranch-mftr — Stonebranch UDM MFTR product-fndn.
//!
//! Distinct from `ontos-wf-job-stonebranch` (UAC workflows). This
//! crate covers the file-transfer arm of the Stonebranch portfolio:
//! Universal Data Mover (UDM) scripts + UAC MFTR-task wrappers.

#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")] pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)] pub include_object_types: Vec<ObjectType>,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType { Task, Workflow, Agent, Calendar, Variable, Schedule, Audit }
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Task, Self::Workflow, Self::Agent, Self::Calendar,
        Self::Variable, Self::Schedule, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Task     => "uc/resources/task",
            Self::Workflow => "uc/resources/workflow",
            Self::Agent    => "uc/resources/agent",
            Self::Calendar => "uc/resources/calendar",
            Self::Variable => "uc/resources/variable",
            Self::Schedule => "uc/resources/trigger",
            Self::Audit    => "uc/resources/auditrecord",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Task     => Some("Task"),
            Self::Workflow => Some("Flow"),
            Self::Agent    => Some("Agent"),
            Self::Calendar => Some("Calendar"),
            Self::Variable => Some("Parameter"),
            Self::Schedule => Some("Schedule"),
            Self::Audit    => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("stonebranch transport: {0}")] Transport(String),
    #[error("stonebranch http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("stonebranch auth rejected: {0}")] AuthRejected(String),
    #[error("stonebranch payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_7() { assert_eq!(ObjectType::ALL.len(), 7); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-stonebranch",
    category: "mftr",
    vendor: "stonebranch",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Transferable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Transfer],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
