//! # product-lnx-srv-wekafs-smb
//!
//! Vendor: WEKA. WekaFS **SMB-server** surface — runs on
//! protocol-gateway nodes within the WekaFS cluster,
//! exposing WekaFS data to SMB2 / SMB3 clients. Sister to
//! [`product-lnx-srv-wekafs-nfs`] +
//! [`product-lnx-srv-wekafs-s3`] (NFS + S3 surfaces against
//! the same data) and to [`product-lnx-srv-wekafs`]
//! (cluster-side native DPDK / RDMA path served to
//! [`product-lnx-clt-wekafs`]).
//!
//! Notable WekaFS SMB surface:
//!   - **Protocol gateways** — WEKA runs Samba on dedicated
//!     gateway pods/processes inside the cluster. Backend is
//!     WekaFS itself (not a separate FSAL).
//!   - **SMB shares** — defined per-cluster, mapped to a
//!     WekaFS filesystem + path. AD-joined or local-user
//!     auth.
//!   - **Cross-protocol locking** — WEKA arbitrates SMB
//!     opens against parallel NFS / S3 / native client
//!     access against the same files.
//!   - **AD integration** — Active Directory bind via the
//!     WMS; user / SID mapping cluster-wide.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `weka cluster info`).
    pub cluster_name: String,
    /// WMS endpoint — REST base
    /// `https://<mgmt_endpoint>:14000`.
    pub mgmt_endpoint: String,
    /// WekaFS filesystem the SMB shares are rooted in.
    pub filesystem: String,
    /// SMB share names. Empty = all SMB shares visible on
    /// the cluster.
    #[serde(default)]
    pub smb_shares: Vec<String>,
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::Tiering,
    asif_entity::FsAttribute::Hpc,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("WMS HTTP error: {0}")]
    Http(String),
    #[error("WMS auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("filesystem `{filesystem}` not found / not authorised")]
    FilesystemNotFound { filesystem: String },
    #[error("SMB share `{share}` not found on cluster `{cluster_name}`")]
    SmbShareNotFound { cluster_name: String, share: String },
    #[error("SMB protocol gateway pod offline: {message}")]
    SmbGatewayDown { message: String },
    #[error("AD bind / Kerberos KDC unreachable: {0}")]
    AdBindFailed(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-wekafs-smb",
    category: "fs",
    vendor: "lnx-srv-wekafs-smb",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
