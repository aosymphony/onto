//! # vendor-controlm
//!
//! Vendor-fndn crate for **BMC Control-M** — folders, smart
//! folders, jobs, calendars, static + quantitative resources, hosts,
//! events, connection profiles, AutoEdit variables, sites, and
//! application groups via the Control-M/Automation API.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    pub server_name: String,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default)]
    pub extract_script_bodies: bool,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Folder, SmartFolder, Job, Calendar, Resource, QuantitativeResource,
    Host, Event, ConnectionProfile, AutoeditVariable, Site, ApplicationGroup,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Folder, Self::SmartFolder, Self::Job, Self::Calendar,
        Self::Resource, Self::QuantitativeResource, Self::Host,
        Self::Event, Self::ConnectionProfile, Self::AutoeditVariable,
        Self::Site, Self::ApplicationGroup,
    ];

    pub fn rest_suffix(&self) -> &'static str {
        match self {
            Self::Folder                => "deploy/folder",
            Self::SmartFolder           => "deploy/smartfolder",
            Self::Job                   => "deploy/jobs",
            Self::Calendar              => "config/server/calendar",
            Self::Resource              => "config/server/resources",
            Self::QuantitativeResource  => "config/server/quantitative",
            Self::Host                  => "config/server/hosts",
            Self::Event                 => "config/server/events",
            Self::ConnectionProfile     => "config/server/connection-profile",
            Self::AutoeditVariable      => "config/server/autoedit",
            Self::Site                  => "config/server/site",
            Self::ApplicationGroup      => "config/server/applicationgroup",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Folder | Self::SmartFolder => Some("Definition"),
            Self::Job                        => Some("Task"),
            Self::Calendar                   => Some("Calendar"),
            Self::Resource | Self::QuantitativeResource | Self::Host => Some("Resource"),
            Self::Event                      => Some("Event"),
            Self::ConnectionProfile          => Some("Connection"),
            Self::AutoeditVariable           => Some("Variable"),
            _ => None,
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("controlm transport error: {0}")]
    Transport(String),
    #[error("controlm http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("controlm auth rejected: {0}")]
    AuthRejected(String),
    #[error("controlm server {0} not found")]
    ServerNotFound(String),
    #[error("controlm payload decode: {0}")]
    DecodeFailed(String),
    #[error("controlm autoedit parse: {0}")]
    AutoeditParseFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-controlm",
    category: "wf",
    vendor: "controlm",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
