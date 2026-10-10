//! # product-lnx-clt-rclone-mount
//!
//! Vendor: rclone authors (open-source). The `rclone mount`
//! FUSE client — exposes any of rclone's 70+ supported
//! backends (S3 / GCS / Azure Blob / Backblaze B2 / Dropbox /
//! OneDrive / Google Drive / SFTP / WebDAV / SMB / FTP /
//! local-FS / etc.) as a local POSIX-shaped mount point.
//!
//! Asymmetric: there is **no `lnx-srv-rclone-mount` sister**
//! — rclone is a *client* tool. The "server" each mount talks
//! to is whatever cloud / NAS / SMB / SFTP backend the rclone
//! remote points at, modelled by the appropriate other
//! `product-*` crate (objstor/aws-s3, lnx-srv-smb-samba, …).
//!
//! Notable surface:
//!   - **Remote** — a named entry in the rclone config
//!     (`rclone config show <name>`) that pins backend type +
//!     credentials.
//!   - **VFS cache mode** — `off` / `minimal` / `writes` /
//!     `full`. Affects POSIX semantics + bandwidth use.
//!   - **--allow-other / --allow-non-empty / --vfs-read-ahead
//!     / --buffer-size** — common tuning knobs.
//!   - **Backend-specific quirks** — case-folding (Windows
//!     remotes), filename escaping (object stores that
//!     disallow some characters), eventual-consistency
//!     gotchas (LIST delays after PUT on some object backends).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Remote name from rclone config (e.g. `mybucket`,
    /// `gdrive`, `nas-smb`).
    pub remote: String,
    /// Optional sub-path within the remote (`remote:path`
    /// syntax — None = root of remote).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_path: Option<String>,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// VFS cache mode.
    #[serde(default)]
    pub vfs_cache_mode: VfsCacheMode,
    /// Path to the rclone config file (default
    /// `~/.config/rclone/rclone.conf`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum VfsCacheMode {
    Off,
    Minimal,
    #[default]
    Writes,
    Full,
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
    asif_entity::FsAttribute::NonPosix,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("rclone mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("rclone binary not installed (rclone package missing)")]
    RcloneMissing,
    #[error("FUSE not loaded / `/dev/fuse` unavailable: {0}")]
    FuseUnavailable(String),
    #[error("remote `{remote}` not found in rclone config")]
    RemoteNotFound { remote: String },
    #[error("backend authentication failed for remote `{remote}`: {message}")]
    BackendAuth { remote: String, message: String },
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
    id: "ontos-fs-lnx-clt-rclone-mount",
    category: "fs",
    vendor: "lnx-clt-rclone-mount",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
