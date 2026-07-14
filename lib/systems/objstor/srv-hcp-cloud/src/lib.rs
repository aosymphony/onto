//! # product-srv-hcp-cloud
//!
//! Vendor: Hitachi Vantara. **HCP for Cloud Scale** — the
//! multi-cloud HCP variant. Differs from the on-prem HCP
//! flavors ([`product-srv-hcp-appliance`], [`product-srv-hcp-vm`],
//! [`product-srv-hcp-ucp`]) in two material ways:
//!   1. The data plane runs on cloud-native object stores
//!      (AWS S3, Azure Blob), not on Hitachi-managed local
//!      drives or VSP — so capacity / durability /
//!      availability tracks the underlying cloud SLA, not
//!      DPL.
//!   2. The control plane is a Kubernetes-deployed
//!      microservices stack — admin endpoints look more like
//!      a SaaS console than the on-prem HCP System Management.
//!
//! S3-compatible API on top, with the HCP-style retention /
//! disposition / multi-tenancy + cross-cloud replication
//! preserved.
//!
//! Notable surface:
//!   - **Cloud account binding** — each storage component
//!     points at an AWS / Azure account that backs the bulk
//!     tier; HCP for Cloud Scale enforces the namespace +
//!     retention semantics on top.
//!   - **K8s-native deploy** — runs on AKS / EKS / GKE
//!     today; on-prem K8s deploy supported for hybrid.
//!   - **S3 endpoint** — typically a vendor-managed FQDN +
//!     IAM-issued access keys.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudBackend {
    Aws,
    Azure,
    Gcp,
    OnPremK8s,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster / instance name as registered with HCP for
    /// Cloud Scale.
    pub cluster_name: String,
    /// Admin / management endpoint URL.
    pub mgmt_endpoint: String,
    /// S3 endpoint URL (the data-plane).
    pub s3_endpoint: String,
    /// Tenant scope. None = system-tenant operations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Bucket / namespace within the tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Cloud backend the bulk-tier sits on.
    pub backend: CloudBackend,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::NonPosix,
    fnas_asset::FsAttribute::Snapshot,
    fnas_asset::FsAttribute::Replication,
    fnas_asset::FsAttribute::Encryption,
    fnas_asset::FsAttribute::Tiering,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Enterprise,
    fnas_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("HCP for Cloud Scale admin HTTP error: {0}")]
    Admin(String),
    #[error("S3 endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("S3 HTTP {status}: {message}")]
    S3Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    S3Auth { status: u16, message: String },
    #[error("cloud backend `{backend:?}` API error: {message}")]
    CloudBackend {
        backend: CloudBackend,
        message: String,
    },
    #[error("tenant `{tenant}` not found in cluster `{cluster_name}`")]
    TenantNotFound { cluster_name: String, tenant: String },
    #[error("namespace `{namespace}` not found in tenant `{tenant}`")]
    NamespaceNotFound { tenant: String, namespace: String },
    #[error("retention class `{class}` blocks delete on `{path}`")]
    RetentionBlocksDelete { class: String, path: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-srv-hcp-cloud",
    category: "objstor",
    vendor: "srv-hcp-cloud",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Bucket)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
