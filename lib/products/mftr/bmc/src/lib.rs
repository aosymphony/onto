//! # product-bmc — BMC Control-M MFTR product-fndn.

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
pub enum ObjectType {
    Folder, Job, Resource, Calendar, Site, TransferTask, AuditLog,
}
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Folder, Self::Job, Self::Resource, Self::Calendar,
        Self::Site, Self::TransferTask, Self::AuditLog,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Folder       => "automation-api/config/server/folders",
            Self::Job          => "automation-api/config/server/jobs",
            Self::Resource     => "automation-api/config/server/resources",
            Self::Calendar     => "automation-api/config/server/calendars",
            Self::Site         => "automation-api/config/mftr/sites",
            Self::TransferTask => "automation-api/config/mftr/transferTasks",
            Self::AuditLog     => "automation-api/audit/server/auditLog",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Folder       => Some("Folder"),
            Self::Job          => Some("Job"),
            Self::Resource     => Some("Resource"),
            Self::Calendar     => Some("Calendar"),
            Self::Site         => Some("Endpoint"),
            Self::TransferTask => Some("Task"),
            Self::AuditLog     => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("bmc transport: {0}")] Transport(String),
    #[error("bmc http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("bmc auth rejected: {0}")] AuthRejected(String),
    #[error("bmc payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_7() { assert_eq!(ObjectType::ALL.len(), 7); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-bmc",
    category: "mftr",
    vendor: "bmc",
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
        assert_eq!(ObjectType::Folder.rest_path(), "automation-api/config/server/folders");
        assert_eq!(ObjectType::Job.rest_path(), "automation-api/config/server/jobs");
        assert_eq!(ObjectType::Resource.rest_path(), "automation-api/config/server/resources");
        assert_eq!(ObjectType::Calendar.rest_path(), "automation-api/config/server/calendars");
        assert_eq!(ObjectType::Site.rest_path(), "automation-api/config/mftr/sites");
        assert_eq!(ObjectType::TransferTask.rest_path(), "automation-api/config/mftr/transferTasks");
        assert_eq!(ObjectType::AuditLog.rest_path(), "automation-api/audit/server/auditLog");
        assert_eq!(ObjectType::Folder.asset_kind(), Some("Folder"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Job"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Site.asset_kind(), Some("Endpoint"));
        assert_eq!(ObjectType::TransferTask.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::AuditLog.asset_kind(), Some("Event"));
    }
}
