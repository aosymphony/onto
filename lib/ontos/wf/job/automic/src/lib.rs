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
pub use fnas_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Migratable, fnas_asset::KnownCapability::Schedulable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Migrate, fnas_asset::KnownAction::Schedule, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
