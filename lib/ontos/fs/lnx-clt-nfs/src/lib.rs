//! # product-lnx-clt-nfs
//!
//! Vendor: open standard. NFS **client** — covers NFSv3
//! (RFC 1813), NFSv4.0 (RFC 7530), NFSv4.1 (RFC 5661) +
//! pNFS, NFSv4.2 (RFC 7862). The negotiated dialect is a
//! [`Config::version`] field rather than a separate product
//! per version. Implementations: Linux kernel `nfs.ko`,
//! macOS `mount_nfs`, Windows Services for NFS, Solaris,
//! BSD. Sister to [`product-lnx-srv-nfs`].
//!
//! Identity is the (server, export, mount_point) triple.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// NFS server hostname / IP.
    pub server: String,
    /// Server-side export path (e.g. `/srv/nfs/data` for
    /// NFSv3, `/data` after pseudo-root traversal for NFSv4).
    pub export: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// NFS dialect to negotiate. Default: NFSv4.2.
    #[serde(default)]
    pub version: NfsVersion,
    /// Sec flavor — `sys`, `krb5`, `krb5i`, `krb5p`, `none`.
    #[serde(default = "default_sec")]
    pub sec: String,
    /// Transport — `tcp` (default) or `udp` (NFSv3 only;
    /// NFSv4 mandates TCP / RDMA).
    #[serde(default = "default_proto")]
    pub proto: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NfsVersion {
    V3,
    V40,
    V41,
    #[default]
    V42,
}

fn default_sec() -> String { "sys".to_string() }
fn default_proto() -> String { "tcp".to_string() }

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Client,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::PosixAcls,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::General,
    fndn_asset::FsAttribute::Lnx,
    fndn_asset::FsAttribute::Mac,
    fndn_asset::FsAttribute::Win,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount.nfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("server `{server}` unreachable / RPC port closed")]
    ServerUnreachable { server: String },
    #[error("export `{export}` not granted to client / not in `exports` list")]
    ExportDenied { export: String },
    #[error("rpcbind / mountd unavailable on server `{server}`: {message}")]
    AuxRpc { server: String, message: String },
    #[error("Kerberos auth failed (sec={sec}): {message}")]
    KerberosAuth { sec: String, message: String },
    #[error("stale NFS file handle on `{mount_point}`")]
    StaleHandle { mount_point: PathBuf },
    #[error("NFSv4 state revoked (server reboot or lease expiry) on `{mount_point}`")]
    StateRevoked { mount_point: PathBuf },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-nfs",
    category: "fs",
    vendor: "lnx-clt-nfs",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
