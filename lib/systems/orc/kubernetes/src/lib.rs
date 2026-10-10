//! # product-kubernetes
//!
//! Vendor: CNCF / Linux Fndn. Product-fndn crate for
//! **Kubernetes** — discovered via `kubectl`. `kubeconfig` and
//! `context` follow standard kubectl conventions; both `None` =
//! kubectl defaults (KUBECONFIG env, then `~/.kube/config`,
//! current-context).
//!
//! Sister to `product-kubevirt` (which models VMs running on top
//! of Kubernetes); both share `kubectl` as their access tool.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::RunnerKind;

/// Default list of resource kinds enumerated when the caller
/// doesn't supply one. Backup-relevant only — excludes Secrets
/// (sensitive) and Pods (ephemeral).
pub const DEFAULT_KINDS: &[&str] = &[
    "namespace",
    "persistentvolume",
    "persistentvolumeclaim",
    "storageclass",
    "statefulset",
    "deployment",
    "daemonset",
    "service",
    "configmap",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Optional explicit kubeconfig path. None = kubectl defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kubeconfig: Option<String>,
    /// Optional explicit context. None = current-context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Resource kinds to enumerate. Empty means use [`DEFAULT_KINDS`].
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("kubectl command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("json: {0}")]
    Json(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-kubernetes",
    category: "orc",
    vendor: "kubernetes",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate, asif_entity::KnownAction::ManageWorkload],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
