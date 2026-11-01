//! # product-aks
//!
//! Vendor: Microsoft. **Azure Kubernetes Service** —
//! Microsoft's managed Kubernetes. Identity is the
//! Azure resource (subscription + resource-group +
//! cluster-name).
//!
//! Notable AKS vocabulary:
//!   - **Resource group** + **subscription** — standard
//!     ARM scoping.
//!   - **Node pools** — system + user pools; per-pool
//!     VM type + auto-scaling + spot pricing.
//!   - **Microsoft Entra ID integration** — RBAC via
//!     Entra (formerly Azure AD) groups; managed-Entra-
//!     RBAC mode (Azure RBAC for k8s authorization)
//!     vs k8s-native RBAC mode.
//!   - **AKS Add-ons** — managed installations of
//!     monitoring (Container Insights), policy
//!     (Gatekeeper), service mesh (Open Service Mesh),
//!     application gateway ingress, etc.
//!   - **Azure CNI** vs **kubenet** — networking model
//!     choice; affects pod-IP allocation + VNet
//!     integration.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Service principal — client-id + secret.
    ServicePrincipal {
        client_id: String,
        client_secret_env: String,
        tenant_id: String,
    },
    /// Managed identity (system-assigned or user-
    /// assigned).
    ManagedIdentity { client_id: Option<String> },
    /// Plain kubeconfig — already contains the
    /// `kubelogin` exec credential plugin.
    Kubeconfig { kubeconfig: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    pub resource_group: String,
    pub subscription: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("ARM API error: {0}")]
    Arm(String),
    #[error("kubectl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    KubectlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("auth error: {0}")]
    Auth(String),
    #[error("cluster `{cluster_name}` not found in resource group `{resource_group}`")]
    ClusterNotFound {
        resource_group: String,
        cluster_name: String,
    },
    #[error("Entra ID RBAC binding for principal `{principal}` failed: {message}")]
    EntraIdRbac {
        principal: String,
        message: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-aks",
    category: "orc",
    vendor: "aks",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable, iasf_entity::KnownCapability::WorkloadManageable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate, iasf_entity::KnownAction::ManageWorkload],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
