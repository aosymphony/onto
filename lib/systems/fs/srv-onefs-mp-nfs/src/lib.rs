//! # product-srv-onefs-mp-nfs
//!
//! Vendor: Dell Technologies. The OneFS **NFS server**
//! surface — sister to [`product-srv-onefs-mp-smb`]. Same
//! cluster identity (cluster name + mgmt endpoint + access
//! zone) as the SMB sibling, but exposes NFS-export-shaped
//! vocabulary instead of SMB-share-shaped vocabulary.
//!
//! Notable NFS-server surface on OneFS:
//!   - **NFS exports** — defined per access zone, referenced
//!     by export id + path. Per-export client list, root-
//!     squash policy, sec flavors, encoding (`utf8`,
//!     `latin1`, …).
//!   - **Protocol versions** — OneFS supports NFSv3 +
//!     NFSv4.0 + NFSv4.1; pNFS not supported (single-namespace
//!     served via the SmartConnect VIP pool, not pNFS).
//!   - **POSIX-mode + NFSv4 ACLs** — OneFS bridges the
//!     unified internal ACL store to either side.
//!   - **Auth providers** — same access-zone auth stack as
//!     SMB (AD, LDAP, NIS, File). `nobody` mapping for
//!     unmapped users.
//!   - **Kerberos** — krb5 / krb5i / krb5p sec flavors,
//!     keytab managed via `isi auth ads`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessPath {
    /// PAPI REST at `https://<cluster>:8080/platform/...`.
    #[default]
    Papi,
    /// `isi` SSH-CLI on a cluster node.
    IsiCli,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `isi cluster identity view`).
    pub cluster_name: String,
    /// Management endpoint — typically a SmartConnect VIP or
    /// a node FQDN. For PAPI: `https://<host>:8080`.
    pub mgmt_endpoint: String,
    /// Optional access zone scope. None = the System zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_zone: Option<String>,
    /// NFS export paths within the access zone. Empty = all
    /// NFS exports visible in the zone.
    #[serde(default)]
    pub nfs_exports: Vec<String>,
    /// Wire access path for the OneFS *control* plane (PAPI
    /// vs `isi` SSH-CLI). Independent of the NFS data path.
    #[serde(default)]
    pub access: AccessPath,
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
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Enterprise,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("PAPI HTTP error: {0}")]
    Http(String),
    #[error("PAPI auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("OneFS PAPI returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("isi CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    IsiCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("access zone `{zone}` does not exist on `{cluster_name}`")]
    AccessZoneNotFound { cluster_name: String, zone: String },
    #[error("NFS export `{export}` does not exist in access zone `{zone}`")]
    NfsExportNotFound { zone: String, export: String },
    #[error("NFS export `{export}` denies client `{client}`")]
    ExportClientDenied { export: String, client: String },
    #[error("Kerberos KDC unreachable for sec=krb5 export `{export}`")]
    KerberosKdcUnreachable { export: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-srv-onefs-mp-nfs",
    category: "fs",
    vendor: "srv-onefs-mp-nfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
