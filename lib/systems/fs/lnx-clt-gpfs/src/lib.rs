//! # product-lnx-clt-gpfs
//!
//! Vendor: IBM. The GPFS / Spectrum Scale / Storage Scale
//! **client** — `mmfs` kernel module + `mmfsd` user-space
//! daemon. Joins an existing cluster as either a "client
//! node" (mounts FS but contributes no NSDs) or a node in
//! a remote-cluster mount (`mmremotefs`).
//!
//! Sister to [`product-lnx-srv-gpfs`] (the cluster-side
//! NSD-server / quorum / manager-node configuration).
//!
//! Identity is the (cluster_name, filesystem, mount_point)
//! triple. The cluster_name is resolved through the local
//! `/var/mmfs/gen/mmsdrfs` config or, for remote-cluster
//! mounts, through the `mmremotecluster` definition.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// GPFS cluster name (matches `mmlscluster` output, or
    /// the remote-cluster name registered with
    /// `mmremotecluster add`).
    pub cluster_name: String,
    /// Filesystem name within the cluster (matches
    /// `mmlsfs all` output, or the remote-FS device-name
    /// registered with `mmremotefs add`).
    pub filesystem: String,
    /// Local mount point — where `mount -t gpfs` exposes
    /// the FS.
    pub mount_point: PathBuf,
    /// Whether this is a remote-cluster mount (vs a member
    /// of the same cluster).
    #[serde(default)]
    pub remote_cluster: bool,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Client,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::NtAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Hpc,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Lnx,
    // GPFS / Storage Scale ships a Windows client (mmwinclient).
    fnas_asset::FsAttribute::Win,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mmfsd not running on client")]
    MmfsdNotRunning,
    #[error("filesystem `{filesystem}` not visible from client (cluster `{cluster_name}` config or remotefs registration missing)")]
    FilesystemNotVisible {
        cluster_name: String,
        filesystem: String,
    },
    #[error("remote cluster `{cluster_name}` unreachable / cipher list mismatch")]
    RemoteClusterUnreachable { cluster_name: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-gpfs",
    category: "fs",
    vendor: "lnx-clt-gpfs",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
