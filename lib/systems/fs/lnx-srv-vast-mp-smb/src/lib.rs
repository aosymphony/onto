//! # product-lnx-srv-vast-mp-smb
//!
//! Vendor: VAST Data. The VAST Data Platform **SMB-server**
//! surface — sister to [`product-lnx-srv-vast-mp-nfs`] +
//! [`product-lnx-srv-vast-mp-s3`] (NFS + S3 surfaces
//! against the *same* DASE element-store namespace) and to
//! [`product-lnx-clt-vast`] (the proprietary VAST client
//! over NFSoRDMA / DASE).
//!
//! The `-mp-` infix flags this as a multiprotocol server
//! surface — the SMB view, NFS view, and S3 view of a given
//! VAST directory share the underlying element-store inode
//! and ACL state. Backup / quiesce coordination must span
//! all three surfaces.
//!
//! The VAST Data Platform: all-flash scale-out storage built
//! on the **DASE** (Disaggregated Shared Everything)
//! architecture — stateless protocol-handler servers
//! ("CNodes") in front of shared NVMe storage enclosures
//! ("DNodes" / DBoxes), connected via NVMe-over-Fabrics.
//! Targeted at AI training data lakes + enterprise file
//! storage where capacity-density and erasure coding
//! economics matter.
//!
//! Notable VAST vocabulary:
//!   - **Cluster (VIP pool)** — the unit of management.
//!     A single namespace exposed via NFS / SMB / S3 over
//!     a load-balanced VIP pool.
//!   - **Element store** — the underlying storage layer
//!     (formerly called the VAST Universal Storage); the
//!     filesystem that backs all protocols.
//!   - **Tenants** — multi-tenant namespace partitioning;
//!     per-tenant quotas, snapshots, replication.
//!   - **Views** — protocol-specific publishing of paths
//!     (an NFS view, an SMB view, an S3 view of the same
//!     underlying directory).
//!   - **Similarity-based reduction** — VAST's
//!     compression / dedup story works across the whole
//!     cluster (rather than per-volume), reducing storage
//!     consumption beyond what conventional dedup hits.
//!   - **Snapshots** — per-view, scheduled or on-demand;
//!     CoW.
//!   - **Replication** — async cross-cluster.
//!   - **DataBase** — VAST's analytics / object-table layer
//!     atop the same DASE substrate (newer addition;
//!     positions VAST against snowflake-style warehouses).
//!
//! Identity is the (cluster_name, mgmt_endpoint, optional
//! tenant) triple. Operations: REST API at
//! `https://<vms_host>/api/...` (the VMS — VAST Management
//! Service), or the Python `vastpy` SDK for scripting.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches the VMS UI cluster identity).
    pub cluster_name: String,
    /// VMS (VAST Management Service) endpoint — typically
    /// a VIP that load-balances across the management
    /// nodes. REST base: `https://<mgmt_endpoint>/api`.
    pub mgmt_endpoint: String,
    /// Optional tenant scope. None = the default tenant.
    /// Multi-tenant clusters scope most operations by tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// SMB view paths within the cluster. Empty = all SMB
    /// views visible.
    #[serde(default)]
    pub smb_views: Vec<String>,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Deduplication,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("REST HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("VMS returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("tenant `{tenant}` not found in cluster `{cluster_name}`")]
    TenantNotFound {
        cluster_name: String,
        tenant: String,
    },
    #[error("view `{view_path}` not found")]
    ViewNotFound { view_path: String },
    #[error("snapshot policy `{policy}` not found")]
    SnapshotPolicyNotFound { policy: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-vast-mp-smb",
    category: "fs",
    vendor: "lnx-srv-vast-mp-smb",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
