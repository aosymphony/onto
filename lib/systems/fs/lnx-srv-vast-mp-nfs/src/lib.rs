//! # product-lnx-srv-vast-mp-nfs
//!
//! Vendor: VAST Data. The VAST Data Platform **NFS-server**
//! surface — sister to [`product-lnx-srv-vast-mp-smb`] +
//! `product-lnx-srv-vast-mp-s3` (in objstor/) +
//! [`product-lnx-clt-vast`].
//!
//! VAST CNodes serve NFSv3 + NFSv4.x against the shared
//! DASE element store. NFSoRDMA fast-path supported on
//! RoCE / IB networks; ordinary TCP NFS works on Ethernet.
//!
//! Notable VAST NFS surface:
//!   - **NFS views** — the protocol-specific publishing of
//!     a directory in the VAST namespace. Per-view client
//!     list, sec flavors (sys / krb5 / krb5i / krb5p),
//!     squash policy, NFSoRDMA opt-in.
//!   - **VIP pool** — load-balances NFS sessions across
//!     CNodes; failover is transparent because CNodes are
//!     stateless (state lives in the element store).
//!   - **Tenant scope** — multi-tenant clusters scope
//!     views per tenant; cross-tenant access not permitted.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches the VMS UI cluster identity).
    pub cluster_name: String,
    /// VMS endpoint — `https://<mgmt_endpoint>/api`.
    pub mgmt_endpoint: String,
    /// Optional tenant scope. None = the default tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// NFS view paths within the cluster. Empty = all NFS
    /// views visible.
    #[serde(default)]
    pub nfs_views: Vec<String>,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Snapshot,
    fnas_asset::FsAttribute::Replication,
    fnas_asset::FsAttribute::Compression,
    fnas_asset::FsAttribute::Deduplication,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Enterprise,
    fnas_asset::FsAttribute::Lnx,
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
    TenantNotFound { cluster_name: String, tenant: String },
    #[error("NFS view `{view_path}` not found")]
    NfsViewNotFound { view_path: String },
    #[error("NFS view `{view_path}` denies client `{client}`")]
    ViewClientDenied { view_path: String, client: String },
    #[error("Kerberos KDC unreachable for sec=krb5 view `{view_path}`")]
    KerberosKdcUnreachable { view_path: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-vast-mp-nfs",
    category: "fs",
    vendor: "lnx-srv-vast-mp-nfs",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
