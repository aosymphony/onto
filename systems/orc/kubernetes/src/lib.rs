//! # product-kubernetes
//!
//! Vendor: CNCF / Linux Foundation. Product-foundation crate for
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

pub use foundation_asset::ExecutorKind;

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
    pub executor: ExecutorKind,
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
