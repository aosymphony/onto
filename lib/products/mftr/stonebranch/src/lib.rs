//! # product-stonebranch-mftr — Stonebranch UDM MFTR product-fndn.
//!
//! Distinct from `ontos-wf-job-stonebranch` (UAC workflows). This
//! crate covers the file-transfer arm of the Stonebranch portfolio:
//! Universal Data Mover (UDM) scripts + UAC MFTR-task wrappers.

#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub use asif_entity::HttpServiceAuth as Auth;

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
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Transferable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Transfer],
    links: &[asif_entity::RelationshipKind::HostedOn],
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
        assert_eq!(ObjectType::Task.rest_path(), "uc/resources/task");
        assert_eq!(ObjectType::Workflow.rest_path(), "uc/resources/workflow");
        assert_eq!(ObjectType::Agent.rest_path(), "uc/resources/agent");
        assert_eq!(ObjectType::Calendar.rest_path(), "uc/resources/calendar");
        assert_eq!(ObjectType::Variable.rest_path(), "uc/resources/variable");
        assert_eq!(ObjectType::Schedule.rest_path(), "uc/resources/trigger");
        assert_eq!(ObjectType::Audit.rest_path(), "uc/resources/auditrecord");
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Flow"));
        assert_eq!(ObjectType::Agent.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Parameter"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Audit.asset_kind(), Some("Event"));
    }
}
