//! # product-dolphinscheduler
//!
//! Vendor-fndn crate for **Apache DolphinScheduler** — ASF
//! distributed visual workflow scheduler. Major presence in China;
//! growing in EU data platforms.
//!
//! REST API base: `<base>/dolphinscheduler/...`. Auth: session-token
//! header issued by `/dolphinscheduler/login` (username +
//! plaintext-over-HTTPS password); token then sent as `token: <t>`
//! header. We model it as a Bearer flow via the canonical
//! `HttpServiceAuth::ApiKey { key }` where `key` is the issued token.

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
    /// Optional project code filter — empty = enumerate all projects.
    #[serde(default)]
    pub project_code: Option<String>,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Project,
    ProcessDefinition,
    ProcessInstance,
    TaskDefinition,
    TaskInstance,
    Schedule,
    WorkerGroup,
    Tenant,
    Resource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Project, Self::ProcessDefinition, Self::ProcessInstance,
        Self::TaskDefinition, Self::TaskInstance, Self::Schedule,
        Self::WorkerGroup, Self::Tenant, Self::Resource,
    ];

    /// REST path suffix below `<base>/dolphinscheduler/`. Paginated
    /// resources use the `/list-paging` suffix; instance-level
    /// simple-array endpoints (worker-groups) don't paginate.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Project           => "projects/list-paging",
            Self::ProcessDefinition => "projects/{project_code}/process-definition",
            Self::ProcessInstance   => "projects/{project_code}/process-instances",
            Self::TaskDefinition    => "projects/{project_code}/task-definition",
            Self::TaskInstance      => "projects/{project_code}/task-instances",
            Self::Schedule          => "projects/{project_code}/schedules",
            Self::WorkerGroup       => "worker-groups",
            Self::Tenant            => "tenants/list-paging",
            Self::Resource          => "resources",
        }
    }

    /// True when this object lives at the instance level (no
    /// project scope needed). Project-scoped resources require
    /// either an explicit `Config::project_code` or an outer
    /// project-enumeration loop.
    pub fn is_instance_level(&self) -> bool {
        matches!(self, Self::Project | Self::WorkerGroup | Self::Tenant | Self::Resource)
    }

    /// True when the endpoint returns a paginated envelope
    /// (`{"data":{"totalList":[...]}}`) rather than a flat array
    /// under `data`.
    pub fn is_paginated(&self) -> bool {
        matches!(
            self,
            Self::Project | Self::ProcessDefinition | Self::ProcessInstance
                | Self::TaskDefinition | Self::TaskInstance | Self::Schedule
                | Self::Tenant | Self::Resource
        )
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Project           => Some("Scope"),
            Self::ProcessDefinition => Some("Definition"),
            Self::ProcessInstance   => Some("Run"),
            Self::TaskDefinition    => Some("Task"),
            Self::TaskInstance      => Some("Run"),
            Self::Schedule          => Some("Calendar"),
            Self::WorkerGroup       => Some("NodeGroup"),
            Self::Tenant            => Some("Scope"),
            Self::Resource          => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("dolphinscheduler transport: {0}")] Transport(String),
    #[error("dolphinscheduler http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("dolphinscheduler auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-dolphinscheduler",
    category: "wf",
    vendor: "dolphinscheduler",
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
        assert_eq!(ObjectType::Project.rest_path(), "projects/list-paging");
        assert_eq!(ObjectType::ProcessDefinition.rest_path(), "projects/{project_code}/process-definition");
        assert_eq!(ObjectType::ProcessInstance.rest_path(), "projects/{project_code}/process-instances");
        assert_eq!(ObjectType::TaskDefinition.rest_path(), "projects/{project_code}/task-definition");
        assert_eq!(ObjectType::TaskInstance.rest_path(), "projects/{project_code}/task-instances");
        assert_eq!(ObjectType::Schedule.rest_path(), "projects/{project_code}/schedules");
        assert_eq!(ObjectType::WorkerGroup.rest_path(), "worker-groups");
        assert_eq!(ObjectType::Tenant.rest_path(), "tenants/list-paging");
        assert_eq!(ObjectType::Resource.rest_path(), "resources");
        assert_eq!(ObjectType::Project.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::ProcessDefinition.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::ProcessInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::TaskDefinition.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::TaskInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::WorkerGroup.asset_kind(), Some("NodeGroup"));
        assert_eq!(ObjectType::Tenant.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Connection"));
    }
}
