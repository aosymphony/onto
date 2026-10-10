//! # product-gke
//!
//! Vendor: Google Cloud. **Google Kubernetes Engine** —
//! GCP's managed Kubernetes service. The original (since
//! 2014) and one of the most feature-mature managed-k8s
//! offerings.
//!
//! Notable GKE vocabulary:
//!   - **Mode** — **Standard** (operator manages node
//!     pools) vs **Autopilot** (Google manages everything
//!     including pod placement; pay-per-pod).
//!   - **Cluster identifier** — `<cluster-name>` +
//!     `<location>` (zonal or regional) + `<project>`.
//!   - **Node pools** — sets of identically-configured
//!     nodes; each pool has its own machine type,
//!     auto-scaling, zone spread.
//!   - **Workload Identity** — bind k8s service accounts
//!     to GCP service accounts for cloud-API auth from
//!     pods.
//!   - **GKE Hub / Fleet** — multi-cluster management
//!     across GKE + Anthos + on-prem.
//!   - **Anthos** — GKE-on-prem / GKE-on-AWS / GKE-on-
//!     Azure variants (managed by Google but running
//!     elsewhere).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Operator manages node pools.
    #[default]
    Standard,
    /// Google manages everything including pod placement.
    Autopilot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Service-account key file.
    ServiceAccount { key_file: PathBuf },
    /// Application Default Credentials.
    Adc,
    /// Plain kubeconfig — already contains the
    /// `gke-gcloud-auth-plugin` exec credential plugin.
    Kubeconfig { kubeconfig: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    pub project: String,
    /// Location — zonal (`us-central1-a`) or regional
    /// (`us-central1`). Affects HA + cost model.
    pub location: String,
    pub mode: Mode,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("GKE Admin API error: {0}")]
    Admin(String),
    #[error("kubectl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    KubectlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("auth error: {0}")]
    Auth(String),
    #[error("cluster `{cluster_name}` not found in project `{project}` location `{location}`")]
    ClusterNotFound {
        project: String,
        location: String,
        cluster_name: String,
    },
    #[error("Workload Identity binding for SA `{ksa}` → `{gsa}` failed: {message}")]
    WorkloadIdentityBinding {
        ksa: String,
        gsa: String,
        message: String,
    },
    #[error("Autopilot constraint rejected pod spec: {0}")]
    AutopilotConstraint(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-gke",
    category: "orc",
    vendor: "gke",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate, asif_entity::KnownAction::ManageWorkload],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
