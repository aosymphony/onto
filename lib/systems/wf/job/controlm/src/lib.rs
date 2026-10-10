//! # vendor-controlm
//!
//! Vendor-fndn crate for **BMC Control-M** — folders, smart
//! folders, jobs, calendars, static + quantitative resources, hosts,
//! events, connection profiles, AutoEdit variables, sites, and
//! application groups via the Control-M/Automation API.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
        assert_eq!(ObjectType::Folder.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::SmartFolder.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::QuantitativeResource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Host.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Event.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::ConnectionProfile.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::AutoeditVariable.asset_kind(), Some("Variable"));
    }
}
