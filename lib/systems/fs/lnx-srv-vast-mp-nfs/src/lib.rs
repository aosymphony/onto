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

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Replication,
    asif_entity::FsAttribute::Compression,
    asif_entity::FsAttribute::Deduplication,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Enterprise,
    asif_entity::FsAttribute::Lnx,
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
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
