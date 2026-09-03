//! # product-lnx-srv-vdura-mp-nfs
//!
//! Vendor: VDURA (formerly Panasas). The PanFS **NFS-gateway**
//! surface — sister to [`product-lnx-srv-vdura-mp-smb`],
//! [`product-lnx-srv-vdura-mp-directflow`], and
//! [`product-lnx-srv-vdura-mp-s3`] (the SMB / DirectFlow /
//! S3 surfaces against the *same* PanFS data, arbitrated by
//! the realm director).
//!
//! The `-mp-` infix flags this as a multiprotocol NAS server
//! surface — backup tooling that wants a consistent snapshot
//! across all clients of the realm must coordinate quiesce
//! across the SMB + NFS + DirectFlow + S3 surfaces.
//!
//! Notable NFS-gateway surface on PanFS:
//!   - **NFS exports** — defined per realm, mapped to a
//!     PanFS volume root or subdirectory. Per-export client
//!     ACL, root-squash, and sec flavor (sys / krb5 / krb5i
//!     / krb5p).
//!   - **Protocol versions** — NFSv3 + NFSv4.0 + NFSv4.1
//!     supported; pNFS not advertised (DirectFlow is the
//!     parallel-access path).
//!   - **POSIX-mode + NFSv4 ACLs** — PanFS bridges its
//!     internal trustee model to either ACL surface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname / management endpoint.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// Optional volume scope. None = realm-wide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// NFS export paths within the realm. Empty = all
    /// realm-visible NFS exports.
    #[serde(default)]
    pub nfs_exports: Vec<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("director CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DirectorCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("realm director `{realm_director}` unreachable")]
    DirectorUnreachable { realm_director: String },
    #[error("realm `{realm}` not found / not authorised")]
    RealmNotFound { realm: String },
    #[error("NFS export `{export}` does not exist in realm `{realm}`")]
    NfsExportNotFound { realm: String, export: String },
    #[error("NFS export `{export}` denies client `{client}`")]
    ExportClientDenied { export: String, client: String },
    #[error("Kerberos KDC unreachable for sec=krb5 export `{export}`")]
    KerberosKdcUnreachable { export: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-vdura-mp-nfs",
    category: "fs",
    vendor: "lnx-srv-vdura-mp-nfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
