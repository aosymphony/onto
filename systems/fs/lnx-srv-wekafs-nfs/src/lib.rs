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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::Tiering,
    foundation_asset::FsAttribute::Hpc,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Lnx,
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
