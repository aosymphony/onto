//! # product-k3s
//!
//! Vendor: CNCF (donated by Rancher Labs / SUSE). **K3s**
//! — a CNCF-graduated lightweight Kubernetes distribution
//! that ships as a single ~50MB binary. Aimed at edge,
//! IoT, CI/CD, and resource-constrained environments
//! where upstream k8s is too heavy.
//!
//! Distinguishing features vs upstream
//! [`product-kubernetes`]:
//!   - **Single binary** — server + agent + tools (helm,
//!     containerd, runc) in one process.
//!   - **Pluggable datastore backend** — sqlite (default,
//!     single-server), embedded etcd (HA), or external
//!     etcd / mysql / postgres / dqlite.
//!   - **Embedded controllers** — service load balancer
//!     (Klipper LB), Ingress (Traefik), local-path
//!     provisioner.
//!   - **Reduced footprint** — non-default features
//!     (cloud providers, in-tree storage drivers,
//!     legacy APIs) stripped out.
//!   - **k3s vs kubectl** — `k3s kubectl` wrapper, or
//!     drop-in `kubectl` against the standard kubeconfig.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Datastore {
    /// SQLite — single-server default.
    #[default]
    Sqlite,
    /// Embedded etcd — HA mode with 3+ servers.
    EmbeddedEtcd,
    /// External etcd / MySQL / PostgreSQL / dqlite.
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Standard kubeconfig at
    /// `/etc/rancher/k3s/k3s.yaml` (root-only on the
    /// server) or operator-supplied path.
    Kubeconfig { kubeconfig: PathBuf },
    /// Service-account token from inside a pod.
    ServiceAccount {
        token_path: PathBuf,
        namespace: String,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    pub api_endpoint: String,
    pub datastore: Datastore,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("kubectl / k3s failed ({phase}): exit={exit_code}, stderr={stderr}")]
    KubectlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("datastore unavailable: {0}")]
    Datastore(String),
    #[error("API HTTP error: {0}")]
    Api(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-k3s",
    category: "orc",
    vendor: "k3s",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate, asif_entity::KnownAction::ManageWorkload],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
