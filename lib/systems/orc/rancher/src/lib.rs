//! # product-rancher
//!
//! Vendor: SUSE (acquired 2020). **Rancher** — multi-
//! cluster Kubernetes management plane. Manages
//! upstream k8s, RKE / RKE2 (Rancher's k8s
//! distributions), K3s, EKS / GKE / AKS, and any other
//! conformant cluster registered into Rancher.
//!
//! Notable Rancher vocabulary:
//!   - **Local cluster** — the cluster Rancher itself
//!     runs on (its own management state lives there).
//!   - **Downstream clusters** — managed clusters
//!     registered under Rancher; identified by name +
//!     uuid.
//!   - **Projects** — Rancher's namespace grouping
//!     concept (a Project is a set of Namespaces with
//!     shared RBAC). Distinct from OpenShift Projects.
//!   - **Fleet** — Rancher's GitOps engine for multi-
//!     cluster continuous delivery.
//!   - **Cluster catalog / Apps** — Helm-chart-based app
//!     catalog shared across managed clusters.
//!
//! Identity is the (rancher_url, downstream_cluster?)
//! pair — operations either target the Rancher mgmt
//! plane itself or a specific downstream cluster.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Rancher API token (Bearer). Generated in the
    /// Rancher UI under user → API & Keys.
    BearerToken { token_env: String },
    /// Kubeconfig that targets the Rancher proxy
    /// endpoint (Rancher proxies kubectl through itself
    /// to downstream clusters).
    Kubeconfig { kubeconfig: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Rancher management URL —
    /// `https://rancher.example.com`.
    pub rancher_url: String,
    /// Optional downstream-cluster ID (e.g.
    /// `c-m-abcd1234`). None = local-cluster operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downstream_cluster: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Rancher API HTTP {status}: {message}")]
    Api { status: u16, message: String },
    #[error("auth error: {0}")]
    Auth(String),
    #[error("downstream cluster `{cluster}` not registered")]
    DownstreamNotRegistered { cluster: String },
    #[error("Fleet sync failed for `{repo}`: {message}")]
    FleetSync { repo: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-rancher",
    category: "orc",
    vendor: "rancher",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable, iasf_entity::KnownCapability::WorkloadManageable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate, iasf_entity::KnownAction::ManageWorkload],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
