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

pub use fndn_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
