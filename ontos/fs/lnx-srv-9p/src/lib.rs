//! # product-lnx-srv-9p
//!
//! Vendor: open standard. 9P **server** — the export side.
//! Implementations:
//!   - **diod** — distributed I/O daemon, the most common
//!     standalone 9P server on Linux (Lawrence Livermore
//!     NL).
//!   - **9pserve** — userspace 9P multiplexer / server
//!     shipped with `plan9port`.
//!   - **QEMU virtio-9p** — host-side `-virtfs ...` exposes
//!     a host directory to the guest as a 9P share.
//!   - **WSL1 host bridge** — Microsoft's hosted Plan 9
//!     server backs WSL1's filesystem path.
//!   - **Plan 9 / 9front native services** — `exportfs`,
//!     `cwfs`, `hjfs`.
//!
//! Sister to [`product-lnx-clt-9p`].

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the exports config (e.g. `/etc/diod.conf`
    /// for diod, the QEMU command line for virtio-9p).
    pub exports_config: PathBuf,
    /// Server flavor — affects which tools / config syntax
    /// the discoverer expects.
    pub flavor: ServerFlavor,
    /// 9P dialects exposed.
    #[serde(default = "default_versions")]
    pub versions: Vec<NinePVersion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NinePVersion {
    V2000,
    V2000u,
    V2000l,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerFlavor {
    Diod,
    Ninepserve,
    QemuVirtio9p,
    Wsl1Host,
    Plan9Native,
}

fn default_versions() -> Vec<NinePVersion> {
    vec![NinePVersion::V2000l]
}

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Server,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::PosixAcls,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::General,
    fndn_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("9p server not running on `{server}`")]
    ServerNotRunning { server: String },
    #[error("exports config `{path}` parse error: {message}")]
    ExportsParse { path: PathBuf, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-9p",
    category: "fs",
    vendor: "lnx-srv-9p",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
