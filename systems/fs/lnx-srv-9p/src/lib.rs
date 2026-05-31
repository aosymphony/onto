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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::General,
    foundation_asset::FsAttribute::Lnx,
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
