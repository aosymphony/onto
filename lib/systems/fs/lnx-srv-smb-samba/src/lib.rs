//! # product-lnx-srv-smb-samba
//!
//! Vendor: Samba Team (open-source). The Samba `smbd`
//! **userspace** SMB server — the dominant Linux / BSD /
//! macOS SMB implementation. Sister to
//! [`product-lnx-srv-smb-ksmbd`] (Linux kernel-mode SMB3) +
//! [`product-lnx-clt-smb`] (mount-side).
//!
//! Notable Samba surface:
//!   - **Shares** — defined in `/etc/samba/smb.conf` (or
//!     drop-ins in `/etc/samba/smb.conf.d/`), each with
//!     per-share `path`, `read only`, `valid users`,
//!     `force user`, vfs_objects, …
//!   - **VFS modules** — Samba's plugin point. Common ones:
//!     `vfs_acl_xattr` (NT-ACLs in xattrs), `vfs_shadow_copy2`
//!     (Windows Previous Versions from snapshots),
//!     `vfs_recycle`, `vfs_audit`.
//!   - **Auth** — standalone (passdb), winbind/AD-domain-
//!     member, AD DC (Samba-as-AD), Kerberos / krb5.keytab.
//!   - **Protocol versions** — Samba can speak SMB1 / SMB2 /
//!     SMB3.x; SMB1 generally disabled at distro level since
//!     2017. Multichannel / SMB Direct (RDMA) supported in
//!     recent Samba but optional.
//!   - **CTDB** — Samba's clustering daemon for active-active
//!     SMB across multiple nodes against shared storage
//!     (typically GPFS or GlusterFS).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the smb.conf (default `/etc/samba/smb.conf`).
    pub smb_conf: PathBuf,
    /// SMB dialects the server exposes. Default: SMB2 +
    /// SMB3.x (SMB1 explicitly excluded for security).
    #[serde(default = "default_dialects")]
    pub dialects: Vec<SmbDialect>,
    /// Whether CTDB clustering is in front of this Samba.
    #[serde(default)]
    pub ctdb_clustered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmbDialect {
    Smb1,
    Smb2,
    Smb21,
    Smb30,
    Smb302,
    Smb311,
}

fn default_dialects() -> Vec<SmbDialect> {
    vec![SmbDialect::Smb2, SmbDialect::Smb21, SmbDialect::Smb30, SmbDialect::Smb311]
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Forks,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("smbd not running on `{server}`")]
    SmbdNotRunning { server: String },
    #[error("smb.conf `{path}` parse error: {message}")]
    SmbConfParse { path: PathBuf, message: String },
    #[error("share `{share}` definition invalid: {message}")]
    ShareInvalid { share: String, message: String },
    #[error("VFS module `{module}` not loaded / not installed")]
    VfsModuleMissing { module: String },
    #[error("winbind / AD KDC unreachable")]
    WinbindKdcUnreachable,
    #[error("CTDB cluster unhealthy: {0}")]
    CtdbUnhealthy(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-smb-samba",
    category: "fs",
    vendor: "lnx-srv-smb-samba",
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
        let expect: Vec<SmbDialect> = vec![SmbDialect::Smb2, SmbDialect::Smb21, SmbDialect::Smb30, SmbDialect::Smb311];
        assert_eq!(default_dialects(), expect);
    }
}
