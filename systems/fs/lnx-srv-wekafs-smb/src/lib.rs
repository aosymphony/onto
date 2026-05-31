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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::NtAcls,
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
    #[error("SMB share `{share}` not found on cluster `{cluster_name}`")]
    SmbShareNotFound { cluster_name: String, share: String },
    #[error("SMB protocol gateway pod offline: {message}")]
    SmbGatewayDown { message: String },
    #[error("AD bind / Kerberos KDC unreachable: {0}")]
    AdBindFailed(String),
    #[error("malformed config: {0}")]
    Config(String),
}
