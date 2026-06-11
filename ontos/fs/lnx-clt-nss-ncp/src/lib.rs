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

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Client,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::NtAcls,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::InheritedRightsFilters,
    fndn_asset::FsAttribute::General,
    fndn_asset::FsAttribute::Lnx,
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
