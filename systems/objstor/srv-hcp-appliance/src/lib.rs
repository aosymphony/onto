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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::NonPosix,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Replication,
    foundation_asset::FsAttribute::Compression,
    foundation_asset::FsAttribute::Deduplication,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::Tiering,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Enterprise,
    foundation_asset::FsAttribute::Lnx,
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
