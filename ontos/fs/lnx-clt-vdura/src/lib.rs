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

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Client,
    fndn_asset::FsAttribute::Distributed,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::Hpc,
    fndn_asset::FsAttribute::Ai,
    fndn_asset::FsAttribute::Lnx,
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
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
