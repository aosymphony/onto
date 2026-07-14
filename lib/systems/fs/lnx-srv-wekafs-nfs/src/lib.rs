//! # product-lnx-srv-wekafs-nfs
//!
//! Vendor: WEKA. WekaFS **NFS-server** surface — runs on
//! protocol-gateway nodes, exposing WekaFS data to NFSv3 +
//! NFSv4.x clients. Sister to
//! [`product-lnx-srv-wekafs-smb`] +
//! [`product-lnx-srv-wekafs-s3`] +
//! [`product-lnx-srv-wekafs`] (cluster-side native).
//!
//! Notable WekaFS NFS surface:
//!   - **Protocol gateways** — WEKA runs Ganesha-derived
//!     userspace NFS in dedicated cluster gateways, with
//!     a WekaFS FSAL.
//!   - **Exports** — defined per-cluster against a WekaFS
//!     filesystem path; per-client lists, sec flavors,
//!     squash policy.
//!   - **Cross-protocol locking** — coordinated with the
//!     SMB / S3 / native client surfaces by the WekaFS
//!     unified locking arbitrator.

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
    /// WekaFS filesystem the NFS exports are rooted in.
    pub filesystem: String,
    /// NFS export paths within the cluster. Empty = all
    /// NFS exports visible.
    #[serde(default)]
    pub nfs_exports: Vec<String>,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Snapshot,
    fnas_asset::FsAttribute::Encryption,
    fnas_asset::FsAttribute::Tiering,
    fnas_asset::FsAttribute::Hpc,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("WMS HTTP error: {0}")]
    Http(String),
    #[error("WMS auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("filesystem `{filesystem}` not found / not authorised")]
    FilesystemNotFound { filesystem: String },
    #[error("NFS export `{export}` not found on cluster `{cluster_name}`")]
    NfsExportNotFound { cluster_name: String, export: String },
    #[error("NFS protocol gateway pod offline: {message}")]
    NfsGatewayDown { message: String },
    #[error("Kerberos KDC unreachable for sec=krb5 export `{export}`")]
    KerberosKdcUnreachable { export: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-wekafs-nfs",
    category: "fs",
    vendor: "lnx-srv-wekafs-nfs",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
