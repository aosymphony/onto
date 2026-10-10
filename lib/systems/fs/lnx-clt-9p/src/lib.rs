//! # product-lnx-clt-9p
//!
//! Vendor: open standard (Plan 9 from Bell Labs, 1990s).
//! 9P **client** — the mount-side. Three dialects in
//! practice: 9P2000 (original), 9P2000.u (Unix extensions
//! — uid/gid/mode), 9P2000.L (Linux extensions — POSIX
//! syscall coverage). Implementations:
//!   - Linux kernel `9p.ko` + `9pnet*.ko` transports
//!     (`virtio` / `tcp` / `unix`),
//!   - WSL1 — Microsoft's Linux-syscall bridge speaks 9P
//!     to the host filesystem,
//!   - QEMU/KVM virtio-9p — `-virtfs` flag for host→guest
//!     directory pass-through,
//!   - Plan 9 + 9front native (cpu-host the OS).
//!
//! Sister to [`product-lnx-srv-9p`].

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// 9P server endpoint — for `tcp` transport this is
    /// `host:port`; for `virtio` it's the mount tag from
    /// the QEMU `-virtfs ...,mount_tag=...` arg; for `unix`
    /// it's the socket path.
    pub server: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// Transport — `tcp`, `virtio`, `unix`, `fd`.
    #[serde(default = "default_trans")]
    pub trans: String,
    /// 9P protocol dialect. Default: 9P2000.L (POSIX-shaped).
    #[serde(default)]
    pub version: NinePVersion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NinePVersion {
    /// Original 9P2000.
    V2000,
    /// 9P2000.u — Unix extensions (uid/gid/mode).
    V2000u,
    /// 9P2000.L — Linux extensions (POSIX syscall coverage).
    #[default]
    V2000l,
}

fn default_trans() -> String { "virtio".to_string() }

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount.9p failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("9p server `{server}` unreachable on transport `{trans}`")]
    ServerUnreachable { server: String, trans: String },
    #[error("9p kernel module not loaded: {0}")]
    KernelModule(String),
    #[error("version negotiation failed (server={server_version}, client={client_version})")]
    VersionMismatch { server_version: String, client_version: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-9p",
    category: "fs",
    vendor: "lnx-clt-9p",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "virtio".to_string();
        assert_eq!(default_trans(), expect);
    }
}
