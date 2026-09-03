//! # vendor-ca-wla
//!
//! Vendor-fndn crate for **Broadcom / CA Workload Automation
//! (CA WLA)** — the non-AutoSys Broadcom WLA family covering CA ESP
//! Workload Automation, CA Jobtrac, dSeries, Workload Automation
//! Edge, and CA Workload Control Center. REST API at
//! `/wla/rest/v1/*`.
//!
//! ## What lives here
//!
//! * [`Config`] — connection + selection config (URL, timeout,
//!   auth, object-type allow-list).
//! * [`ObjectType`] — the closed taxonomy of CA WLA object kinds
//!   the discoverer can enumerate.
//! * [`Auth`] — re-export of the canonical
//!   [`iasf_entity::HttpServiceAuth`]; CA WLA natively uses Basic + Bearer
//!   but operators are free to plug in any canonical variant.
//! * [`Error`] — vendor-scoped error type, convertible into
//!   [`iasf_entity::CredentialKind`]-agnostic generic discovery errors at
//!   the discoverer boundary.
//!
//! ## Why a dedicated vendor crate
//!
//! Vendor types are needed by callers other than the discoverer
//! (gap-analysis, capacity planning, catalog tooling). Splitting
//! them out of the discoverer crate lets those callers depend on
//! the typed vocabulary without dragging in the full HTTP runner.
//! Uniform names across vendor crates (`Config`, `ObjectType`,
//! `Auth`, `Error`) also enable single-pass macros and codegen.
//!
//! | CA WLA concept      | AO `WorkflowKind`    |
//! |---------------------|----------------------|
//! | Application         | `Definition`         |
//! | Job                 | `Task`               |
//! | Job Run             | `Run`                |
//! | Calendar            | `Calendar`           |
//! | Resource            | `Resource`           |
//! | Agent               | `Resource`           |
//! | Variable            | `Variable`           |
//! | Event               | `Event`              |
//! | Alert               | `Event`              |
//! | Credential          | `Connection`         |

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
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
    Application, Job, JobRun, Calendar, Resource, Agent,
    Variable, Event, Alert, Credential,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Application, Self::Job, Self::JobRun, Self::Calendar,
        Self::Resource, Self::Agent, Self::Variable, Self::Event,
        Self::Alert, Self::Credential,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Application => "wla/rest/v1/application",
            Self::Job         => "wla/rest/v1/job",
            Self::JobRun      => "wla/rest/v1/jobrun",
            Self::Calendar    => "wla/rest/v1/calendar",
            Self::Resource    => "wla/rest/v1/resource",
            Self::Agent       => "wla/rest/v1/agent",
            Self::Variable    => "wla/rest/v1/variable",
            Self::Event       => "wla/rest/v1/event",
            Self::Alert       => "wla/rest/v1/alert",
            Self::Credential  => "wla/rest/v1/credential",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Application                       => Some("Definition"),
            Self::Job                               => Some("Task"),
            Self::JobRun                            => Some("Run"),
            Self::Calendar                          => Some("Calendar"),
            Self::Resource | Self::Agent            => Some("Resource"),
            Self::Variable                          => Some("Variable"),
            Self::Event | Self::Alert               => Some("Event"),
            Self::Credential                        => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("ca-wla transport: {0}")] Transport(String),
    #[error("ca-wla http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("ca-wla auth rejected: {0}")] AuthRejected(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_10() { assert_eq!(ObjectType::ALL.len(), 10); }
    #[test] fn rest_paths_unique() {
        let mut p: Vec<&str> = ObjectType::ALL.iter().map(|t| t.rest_path()).collect();
        p.sort(); p.dedup(); assert_eq!(p.len(), 10);
    }
    #[test] fn asset_kind_mapping() {
        assert_eq!(ObjectType::Application.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Agent.asset_kind(), Some("Resource"));
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-ca-wla",
    category: "wf",
    vendor: "ca-wla",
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
    }
}
