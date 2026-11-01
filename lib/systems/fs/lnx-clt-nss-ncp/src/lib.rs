//! # product-lnx-clt-nss-ncp
//!
//! Vendor: OpenText (Novell lineage). The NSS / NCP
//! **client** — the proprietary `novfs` kernel module
//! (and the historical upstream `ncpfs` module, removed
//! in Linux 4.17 / 2018) that mounts NSS volumes hosted
//! by Open Enterprise Server via the NCP wire protocol.
//! Native trustee + IRF surface — the SMB/CIFS bridge
//! flattens those, so the proprietary client is the only
//! way to keep that detail intact end-to-end. Sister to
//! [`product-lnx-srv-nss`].
//!
//! Identity is the (oes_server, volume, mount_point)
//! triple.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// OES server hostname the client connects to.
    pub oes_server: String,
    /// NSS volume name to mount.
    pub volume: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// eDirectory context for trustee / identity resolution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edirectory_context: Option<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Client,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::InheritedRightsFilters,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("ncp mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("OES server `{oes_server}` unreachable")]
    OesUnreachable { oes_server: String },
    #[error("novfs / ncpfs kernel module not loaded: {0}")]
    KernelModule(String),
    #[error("eDirectory lookup failed: {0}")]
    EDirectory(String),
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
    id: "ontos-fs-lnx-clt-nss-ncp",
    category: "fs",
    vendor: "lnx-clt-nss-ncp",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
