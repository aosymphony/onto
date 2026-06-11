//! # product-srv-weka-appliance-smb
//!
//! Vendor: WEKA. The **WEKApod hardware appliance**
//! SMB-server gateway — Samba in dedicated protocol-gateway
//! pods inside the WEKApod nodes, exposing WekaFS data to
//! SMB2 / SMB3 clients. Distinct from the software-FS
//! [`product-lnx-srv-wekafs-smb`] by form-factor (appliance
//! identity + vendor-managed firmware + sizing). Sister to
//! [`product-srv-weka-appliance-fs`] +
//! [`product-srv-weka-appliance-nfs`] +
//! [`product-weka-appliance`].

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
    /// WEKApod model line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appliance_model: Option<String>,
}

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Server,
    fndn_asset::FsAttribute::Distributed,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::NtAcls,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::Snapshot,
    fndn_asset::FsAttribute::Encryption,
    fndn_asset::FsAttribute::Tiering,
    fndn_asset::FsAttribute::Hpc,
    fndn_asset::FsAttribute::Ai,
    fndn_asset::FsAttribute::Enterprise,
    fndn_asset::FsAttribute::Lnx,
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
    #[error("SMB protocol-gateway pod offline on appliance: {message}")]
    SmbGatewayDown { message: String },
    #[error("AD bind / Kerberos KDC unreachable: {0}")]
    AdBindFailed(String),
    #[error("WEKApod firmware mismatch on gateway node `{node}`: cluster requires `{required}`, found `{actual}`")]
    FirmwareMismatch {
        node: String,
        required: String,
        actual: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-srv-weka-appliance-smb",
    category: "fs",
    vendor: "srv-weka-appliance-smb",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
