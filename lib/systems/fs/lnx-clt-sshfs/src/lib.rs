//! # product-lnx-clt-sshfs
//!
//! Vendor: open-source (libfuse project / SSHFS upstream).
//! SSHFS — FUSE filesystem layered over SFTP. Asymmetric:
//! the **client** side is the FUSE driver (`sshfs` binary)
//! that mounts a remote directory; the **server** side is
//! a stock SSH daemon (`sshd`) with SFTP enabled — there
//! is no separate "sshfs-server" software, so this product
//! has no `-server` sister crate. (The sshd is modelled
//! outside the fs/ family — it's an SSH/host-management
//! product, not a filesystem product.)
//!
//! Identity is the (host, remote_path, mount_point) triple.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// SSH host — `[user@]host[:port]`.
    pub host: String,
    /// Remote directory path (e.g. `/home/alice/data`).
    pub remote_path: PathBuf,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// SSH key file (None = use ssh-agent / ssh-config
    /// default identity).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_file: Option<PathBuf>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Client,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
    iasf_entity::FsAttribute::Mac,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("sshfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    SshfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("ssh host `{host}` unreachable")]
    HostUnreachable { host: String },
    #[error("ssh auth failed for `{host}`: {message}")]
    SshAuth { host: String, message: String },
    #[error("sftp subsystem unavailable on `{host}` — sshd needs `Subsystem sftp …`")]
    SftpSubsystemMissing { host: String },
    #[error("FUSE not loaded / `/dev/fuse` unavailable: {0}")]
    FuseUnavailable(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-sshfs",
    category: "fs",
    vendor: "lnx-clt-sshfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
