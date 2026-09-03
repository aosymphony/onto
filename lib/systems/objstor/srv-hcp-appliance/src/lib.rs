//! # product-srv-hcp-appliance
//!
//! Vendor: Hitachi Vantara. **Hitachi Content Platform**
//! (HCP) — pre-integrated hardware + software object store
//! shipped as the S-series (capacity) and G-series
//! (performance) HCP nodes. The typical enterprise HCP
//! deployment. Sister to [`product-srv-hcp-vm`] (virtual
//! appliance), [`product-srv-hcp-ucp`] (converged on Hitachi
//! UCP), and [`product-srv-hcp-cloud`] (HCP for Cloud Scale on
//! AWS / Azure).
//!
//! Notable HCP vocabulary:
//!   - **Tenant** — top-level access-control + namespace
//!     boundary. Multi-tenant cluster scopes most ops by
//!     tenant.
//!   - **Namespace** — a bucket-equivalent within a tenant.
//!     Per-namespace retention / disposition / DPL (data
//!     protection level) policy.
//!   - **HCP Anywhere** — HCP's file-sync-and-share product
//!     (separate licensing).
//!   - **DPL** — data-protection level (1 / 2 / 3 / EC
//!     erasure coding). Ingest cost vs durability trade-off.
//!   - **Retention class** — WORM with vendor-attestable
//!     legal-hold semantics; common in regulated
//!     industries.
//!   - **SAIN / RAIN** — internal-storage redundancy
//!     topologies (SAIN = SAN-attached, RAIN =
//!     redundant-array-of-independent-nodes).
//!
//! Wire surfaces:
//!   - **HS3** — HCP's S3-compatible API (path-style).
//!   - **HS-REST** — HCP's native REST API (richer than HS3
//!     for namespace + retention ops).
//!   - **HSwift** — OpenStack Swift compat.
//!   - **CIFS / NFS** — gateway protocols against namespaces
//!     (with caveats around HCP's WORM semantics).
//!
//! Identity: (cluster_name, mgmt_endpoint, tenant) triple.
//! Operations: REST API at `https://<mgmt>:9090/mapi/...`
//! (System Management API) or `https://<tenant>.<cluster>/`
//! for HS3 / HS-REST data-plane.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HcpSeries {
    /// G-series — performance-tier HCP nodes (NVMe / SSD).
    G,
    /// S-series — capacity-tier HCP nodes (HDD bulk).
    #[default]
    S,
    /// Mixed cluster (G + S nodes in tiered SmartPools).
    Mixed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches HCP System Management UI).
    pub cluster_name: String,
    /// System Management API endpoint —
    /// `https://<mgmt>:9090/mapi`.
    pub mgmt_endpoint: String,
    /// Tenant scope. None = system-tenant operations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Namespace within the tenant. None = tenant-wide ops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// HCP node series (form-factor — per-cluster fact, not
    /// per-namespace).
    #[serde(default)]
    pub series: HcpSeries,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Deduplication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Tiering,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("System Management API HTTP error: {0}")]
    Mapi(String),
    #[error("HS3 / HS-REST data-plane HTTP {status}: {message}")]
    Hs { status: u16, message: String },
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("tenant `{tenant}` not found in cluster `{cluster_name}`")]
    TenantNotFound { cluster_name: String, tenant: String },
    #[error("namespace `{namespace}` not found in tenant `{tenant}`")]
    NamespaceNotFound { tenant: String, namespace: String },
    #[error("retention class `{class}` blocks delete on `{path}`")]
    RetentionBlocksDelete { class: String, path: String },
    #[error("DPL `{dpl}` ingest target unreachable — write rejected")]
    DplIngestUnavailable { dpl: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-srv-hcp-appliance",
    category: "objstor",
    vendor: "srv-hcp-appliance",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
