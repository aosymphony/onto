//! # product-anow
//!
//! Vendor: **Beta Systems Software AG**. Product: **ANOW!** (also styled
//! `ANOW!360` / `ANOW! Automate`) — workload-automation / job-scheduling
//! platform. The HTTP surface is an RPC-style REST API on top of the
//! SmartGWT `RestDataSource` framework, served from `/automatenow/api/`.
//!
//! Read-only discoverers care about the design-time graph + execution
//! infrastructure: processing templates (jobs / workflows / schedules),
//! their dependencies and triggers, the agents and server nodes that
//! run them, and the endpoints they connect to.
//!
//! Auth is Bearer-token over HTTPS. ANOW! supports two issuance flows:
//!   1. A pre-issued access-token/refresh-token pair generated from the
//!      ANOW! UI by the operator (the cleanest path for headless
//!      discovery — set `HttpServiceAuth::OAuth2 { access_token, … }`).
//!   2. Username + AES-encrypted password posted to
//!      `/automatenow/api/login/authenticate`, which returns the same
//!      Bearer pair. The encryption scheme is fragile (uses a 16-byte
//!      key shipped with the SmartGWT client) and is **not modelled
//!      here**; pre-issue the token instead.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Base URL of the ANOW! instance, e.g. `https://anow.example.com`.
    /// The crate appends `/automatenow/api/<resource>/read` itself —
    /// do not include the `/automatenow/api/` suffix.
    pub base_url: String,
    /// Tenant scope. ANOW! uses an empty string for the default tenant.
    #[serde(default)]
    pub domain: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// Subset of object types to discover. Empty = all wired types.
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Row-window page size — ANOW! pagination is via
    /// `_startRow` / `_endRow`, not cursors.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    /// Archived templates are usually irrelevant to a live discovery.
    /// Default = false (skip archived).
    #[serde(default)]
    pub include_archived: bool,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

/// ANOW! resources surfaced to AO. The variants map 1:1 to the
/// `/automatenow/api/<resource>/read` REST resource name; the
/// `resource_path()` helper returns that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Design-time object — covers jobs, workflows, and schedule templates.
    /// `processingType` field on each row says which it is.
    ProcessingTemplate,
    /// Edges of the job-dependency graph.
    ProcessingTemplateDependency,
    /// Time-based scheduling triggers (cron-style).
    ProcessingTimeTrigger,
    /// Event-based triggers (external signals).
    ProcessingEvent,
    /// Action hooks bound to processing templates.
    ProcessingTemplateAction,
    /// Executor — the ANOW! agent running on a host.
    Agent,
    /// Logical host registration.
    ServerNode,
    /// Named pool / queue of server nodes.
    ServerNodeGroup,
    /// External-system connection (DB, REST, file system, …).
    Endpoint,
    /// Tenancy / scope partition.
    Domain,
    /// Object-tree folder.
    Folder,
    /// Free-form label.
    Tag,
    /// Resource quota counter.
    Resource,
    /// External data source the engine reads from.
    DataSource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::ProcessingTemplate,
        Self::ProcessingTemplateDependency,
        Self::ProcessingTimeTrigger,
        Self::ProcessingEvent,
        Self::ProcessingTemplateAction,
        Self::Agent,
        Self::ServerNode,
        Self::ServerNodeGroup,
        Self::Endpoint,
        Self::Domain,
        Self::Folder,
        Self::Tag,
        Self::Resource,
        Self::DataSource,
    ];

    /// REST resource name used as the path segment in
    /// `POST /automatenow/api/<resource>/read`.
    pub fn resource_path(&self) -> &'static str {
        match self {
            Self::ProcessingTemplate            => "processingTemplate",
            Self::ProcessingTemplateDependency  => "processingTemplateDependency",
            Self::ProcessingTimeTrigger         => "processingTimeTrigger",
            Self::ProcessingEvent               => "processingEvent",
            Self::ProcessingTemplateAction      => "processingTemplateAction",
            Self::Agent                         => "agent",
            Self::ServerNode                    => "serverNode",
            Self::ServerNodeGroup               => "serverNodeGroup",
            Self::Endpoint                      => "endpoint",
            Self::Domain                        => "domain",
            Self::Folder                        => "folder",
            Self::Tag                           => "tag",
            Self::Resource                      => "resource",
            Self::DataSource                    => "dataSource",
        }
    }

    /// Best-fit AO asset-kind label for emitter use.
    pub fn asset_kind(&self) -> &'static str {
        match self {
            Self::ProcessingTemplate           => "Definition",
            Self::ProcessingTemplateDependency => "Dependency",
            Self::ProcessingTimeTrigger        => "Calendar",
            Self::ProcessingEvent              => "Event",
            Self::ProcessingTemplateAction     => "Task",
            Self::Agent                        => "Agent",
            Self::ServerNode                   => "Node",
            Self::ServerNodeGroup              => "NodeGroup",
            Self::Endpoint                     => "Connection",
            Self::Domain                       => "Scope",
            Self::Folder                       => "Folder",
            Self::Tag                          => "Tag",
            Self::Resource                     => "Resource",
            Self::DataSource                   => "Connection",
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("anow transport: {0}")]
    Transport(String),
    #[error("anow http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("anow auth rejected: {0}")]
    AuthRejected(String),
    #[error("anow oauth refresh failed: {0}")]
    OAuthRefresh(String),
    #[error("anow resource {0} not accessible (role/ACL?)")]
    ResourceNotAccessible(String),
    #[error("anow payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_14() {
        assert_eq!(ObjectType::ALL.len(), 14);
    }

    #[test]
    fn resource_paths_unique() {
        let mut t: Vec<&str> = ObjectType::ALL.iter().map(|o| o.resource_path()).collect();
        t.sort();
        t.dedup();
        assert_eq!(t.len(), 14);
    }

    #[test]
    fn beta_systems_core_resources() {
        // Anchor the canonical SmartGWT resource names so a rename in
        // ANOW! upstream surfaces as a test failure here.
        assert_eq!(ObjectType::ProcessingTemplate.resource_path(), "processingTemplate");
        assert_eq!(ObjectType::Agent.resource_path(), "agent");
        assert_eq!(ObjectType::Endpoint.resource_path(), "endpoint");
        assert_eq!(ObjectType::ProcessingTimeTrigger.resource_path(), "processingTimeTrigger");
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-anow",
    category: "wf",
    vendor: "anow",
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
        let expect: u32 = 100;
        assert_eq!(default_page_size(), expect);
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
        assert_eq!(ObjectType::ProcessingTemplate.asset_kind(), "Definition");
        assert_eq!(ObjectType::ProcessingTemplateDependency.asset_kind(), "Dependency");
        assert_eq!(ObjectType::ProcessingTimeTrigger.asset_kind(), "Calendar");
        assert_eq!(ObjectType::ProcessingEvent.asset_kind(), "Event");
        assert_eq!(ObjectType::ProcessingTemplateAction.asset_kind(), "Task");
        assert_eq!(ObjectType::Agent.asset_kind(), "Agent");
        assert_eq!(ObjectType::ServerNode.asset_kind(), "Node");
        assert_eq!(ObjectType::ServerNodeGroup.asset_kind(), "NodeGroup");
        assert_eq!(ObjectType::Endpoint.asset_kind(), "Connection");
        assert_eq!(ObjectType::Domain.asset_kind(), "Scope");
        assert_eq!(ObjectType::Folder.asset_kind(), "Folder");
        assert_eq!(ObjectType::Tag.asset_kind(), "Tag");
        assert_eq!(ObjectType::Resource.asset_kind(), "Resource");
        assert_eq!(ObjectType::DataSource.asset_kind(), "Connection");
    }
}
