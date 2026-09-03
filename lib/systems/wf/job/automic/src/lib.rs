//! # vendor-automic
//!
//! Vendor-fndn crate for **Broadcom Automic Workload Automation**
//! (formerly CA Automic Automation, historical UC4) — workflows, jobs,
//! calendars, resources, events, variables, agents, login objects,
//! queue objects, and ASL script bodies.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

// Automic uses Basic auth's `realm` field for the AE "department"
// sub-scope that all on-prem installs require alongside user/password.
pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub client: u32,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    #[serde(default)]
    pub extract_script_bodies: bool,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 50 }

/// Automic object types in AE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ObjectType {
    Jobs, Jobp, Jsch, Cale, Evnt, Vara, Login, Conn,
    Queue, Host, Jobi, Sync, Call, Notification, Usrg, Pkg,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Jobs, Self::Jobp, Self::Jsch, Self::Cale, Self::Evnt,
        Self::Vara, Self::Login, Self::Conn, Self::Queue, Self::Host,
        Self::Jobi, Self::Sync, Self::Call, Self::Notification,
        Self::Usrg, Self::Pkg,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Jobs         => "objects/JOBS",
            Self::Jobp         => "objects/JOBP",
            Self::Jsch         => "objects/JSCH",
            Self::Cale         => "objects/CALE",
            Self::Evnt         => "objects/EVNT",
            Self::Vara         => "objects/VARA",
            Self::Login        => "objects/LOGIN",
            Self::Conn         => "objects/CONN",
            Self::Queue        => "objects/QUEUE",
            Self::Host         => "objects/HOST",
            Self::Jobi         => "objects/JOBI",
            Self::Sync         => "objects/SYNC",
            Self::Call         => "objects/CALL",
            Self::Notification => "objects/NOTIFICATION",
            Self::Usrg         => "objects/USRG",
            Self::Pkg          => "objects/PKG",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Jobs | Self::Jobi => Some("Task"),
            Self::Jobp | Self::Jsch => Some("Definition"),
            Self::Cale              => Some("Calendar"),
            Self::Evnt              => Some("Event"),
            Self::Vara              => Some("Variable"),
            Self::Login | Self::Conn => Some("Connection"),
            Self::Queue | Self::Host | Self::Sync => Some("Resource"),
            _ => None,
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("automic transport error: {0}")]
    Transport(String),
    #[error("automic http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("automic auth rejected: {0}")]
    AuthRejected(String),
    #[error("automic client {0} not found or access denied")]
    ClientNotFound(u32),
    #[error("automic object type {0:?} unsupported on this AE version")]
    UnsupportedObjectType(ObjectType),
    #[error("automic payload decode: {0}")]
    DecodeFailed(String),
    #[error("automic asl parse: {0}")]
    AslParseFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-automic",
    category: "wf",
    vendor: "automic",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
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
        let expect: u32 = 50;
        assert_eq!(default_page_size(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a blanked
    //! return must fail here, not surface as a wrong REST call or a
    //! missing asset kind at a customer.
    use super::*;

    #[test]
    fn rest_path_is_objects_slash_upper_name_for_every_variant() {
        for t in ObjectType::ALL {
            // the serde name IS the upper-case variant name (rename_all)
            let name = serde_json::to_string(t).unwrap();
            let name = name.trim_matches('"');
            assert_eq!(t.rest_path(), format!("objects/{name}"), "{t:?}");
        }
    }

    #[test]
    fn asset_kind_table_is_exact() {
        use ObjectType as T;
        let expect = [
            (T::Jobs, Some("Task")), (T::Jobi, Some("Task")),
            (T::Jobp, Some("Definition")), (T::Jsch, Some("Definition")),
            (T::Cale, Some("Calendar")), (T::Evnt, Some("Event")),
            (T::Vara, Some("Variable")),
            (T::Login, Some("Connection")), (T::Conn, Some("Connection")),
            (T::Queue, Some("Resource")), (T::Host, Some("Resource")),
            (T::Sync, Some("Resource")),
            (T::Call, None), (T::Notification, None), (T::Usrg, None),
            (T::Pkg, None),
        ];
        assert_eq!(expect.len(), ObjectType::ALL.len());
        for (t, kind) in expect {
            assert_eq!(t.asset_kind(), kind, "{t:?}");
        }
    }
}
