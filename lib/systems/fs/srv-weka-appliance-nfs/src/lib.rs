//! # product-srv-weka-appliance-nfs
//!
//! Vendor: WEKA. The **WEKApod hardware appliance**
//! NFS-server gateway — Ganesha-derived userspace NFS in
//! protocol-gateway pods inside the WEKApod nodes, exposing
//! WekaFS data to NFSv3 + NFSv4.x clients. Distinct from
//! the software-FS [`product-lnx-srv-wekafs-nfs`] by
//! form-factor (appliance identity + vendor-managed
//! firmware + sizing). Sister to
//! [`product-srv-weka-appliance-fs`] +
//! [`product-srv-weka-appliance-smb`] +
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
    /// WekaFS filesystem the NFS exports are rooted in.
    pub filesystem: String,
    /// NFS export paths within the cluster. Empty = all
    /// NFS exports visible.
    #[serde(default)]
    pub nfs_exports: Vec<String>,
    /// WEKApod model line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appliance_model: Option<String>,
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::Tiering,
    asif_entity::FsAttribute::Hpc,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Enterprise,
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
    #[error("NFS export `{export}` not found on cluster `{cluster_name}`")]
    NfsExportNotFound { cluster_name: String, export: String },
    #[error("NFS protocol-gateway pod offline on appliance: {message}")]
    NfsGatewayDown { message: String },
    #[error("Kerberos KDC unreachable for sec=krb5 export `{export}`")]
    KerberosKdcUnreachable { export: String },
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
    id: "ontos-fs-srv-weka-appliance-nfs",
    category: "fs",
    vendor: "srv-weka-appliance-nfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
