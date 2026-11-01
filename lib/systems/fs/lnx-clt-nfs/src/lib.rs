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

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Client,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
    iasf_entity::FsAttribute::Mac,
    iasf_entity::FsAttribute::Win,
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
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "sys".to_string();
        assert_eq!(default_sec(), expect);
        let expect: String = "tcp".to_string();
        assert_eq!(default_proto(), expect);
    }
}
