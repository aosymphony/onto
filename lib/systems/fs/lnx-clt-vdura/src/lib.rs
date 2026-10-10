//! # product-lnx-clt-vdura
//!
//! Vendor: VDURA (formerly Panasas). The PanFS
//! **DirectFlow client** — kernel module on a Linux compute
//! node that talks the proprietary PanFS parallel-object
//! protocol directly to the realm's storage nodes (bypasses
//! NFS / SMB for performance). Sister to
//! [`product-lnx-srv-vdura-mp-smb`].
//!
//! Identity is the (realm, mount_point) pair.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname — the client bootstraps
    /// against the director to learn the realm topology.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// Local mount point for the DirectFlow mount.
    pub mount_point: PathBuf,
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Hpc,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("DirectFlow mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("realm director `{realm_director}` unreachable from client")]
    DirectorUnreachable { realm_director: String },
    #[error("PanFS kernel module not loaded: {0}")]
    KernelModule(String),
    #[error("io error on `{mount_point}`: {message}")]
    Io {
        mount_point: PathBuf,
        message: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-vdura",
    category: "fs",
    vendor: "lnx-clt-vdura",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
