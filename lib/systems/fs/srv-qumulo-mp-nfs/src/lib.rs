//! # product-srv-qumulo-mp-nfs
//!
//! Vendor: Qumulo Inc. **Qumulo Core** scale-out NAS — this
//! crate scopes specifically to Qumulo's **NFS-server**
//! surface. Sister to [`product-srv-qumulo-mp-smb`] +
//! [`product-srv-qumulo-mp-s3`] (SMB + S3 surfaces against
//! the *same data* via Qumulo's unified ACL arbitrator).
//!
//! ## The `-mp-` infix
//!
//! `mp` = **multiprotocol**. Same files NFS clients see are
//! also reachable via SMB and S3, with cross-protocol locking
//! + permission semantics handled by the cluster. Backup
//! tooling that wants a coherent snapshot must coordinate
//! quiesce across all three surfaces.
//!
//! Notable NFS-server surface on Qumulo:
//!   - **Exports** — defined cluster-wide via REST / `qq nfs
//!     add_export`; per-export client list, sec flavors,
//!     read-only / read-write, host restrictions.
//!   - **Protocol versions** — NFSv3 + NFSv4.1 supported
//!     (NFSv4.0 + pNFS not advertised).
//!   - **POSIX-mode + NFSv4 ACLs** — Qumulo bridges the
//!     unified ACL store to either side; ACL semantics match
//!     SMB clients reading the same paths.
//!   - **Auth** — sys (uid/gid) + krb5 / krb5i / krb5p; AD-
//!     bound clusters can map user identity from the same
//!     identity store as SMB.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Hosting {
    #[default]
    OnPrem,
    CloudAws,
    CloudAzure,
    CloudGcp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `qq node_state get`).
    pub cluster_name: String,
    /// Management endpoint — typically a node FQDN or a
    /// load-balancer VIP. REST base:
    /// `https://<mgmt_endpoint>:8000`.
    pub mgmt_endpoint: String,
    /// Hosting model.
    #[serde(default)]
    pub hosting: Hosting,
    /// NFS export paths within the cluster. Empty = all
    /// NFS exports visible.
    #[serde(default)]
    pub nfs_exports: Vec<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("REST HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Qumulo REST returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("qq CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    QqCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("NFS export `{export}` not found on cluster `{cluster_name}`")]
    NfsExportNotFound { cluster_name: String, export: String },
    #[error("NFS export `{export}` denies client `{client}`")]
    ExportClientDenied { export: String, client: String },
    #[error("Kerberos KDC unreachable for sec=krb5 export `{export}`")]
    KerberosKdcUnreachable { export: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-srv-qumulo-mp-nfs",
    category: "fs",
    vendor: "srv-qumulo-mp-nfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
