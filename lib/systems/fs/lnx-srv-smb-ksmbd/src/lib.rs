//! # product-lnx-srv-smb-ksmbd
//!
//! Vendor: Linux kernel community (originally cifsd, renamed
//! ksmbd; mainlined in Linux 5.15 / 2021). Linux kernel-mode
//! SMB3 server — runs in-kernel for lower per-request latency
//! than userspace Samba, at the cost of a narrower feature
//! surface (no SMB1, no NTFS-style ACL VFS modules, no AD-DC
//! mode, no CTDB clustering). Sister to
//! [`product-lnx-srv-smb-samba`] (userspace) +
//! [`product-lnx-clt-smb-kcifs`] (mount-side).
//!
//! Notable ksmbd surface:
//!   - **Shares** — defined in `/etc/ksmbd/ksmbd.conf` (or
//!     `/etc/ksmbd/smb.conf` on some distros). Same syntax
//!     as Samba's smb.conf for the subset ksmbd supports.
//!   - **ksmbd.mountd** — the userspace control daemon that
//!     authenticates connections + hands sessions to the
//!     kernel module. Without it loaded, the kernel module
//!     does nothing.
//!   - **Protocol versions** — ksmbd implements SMB2 / SMB3 /
//!     SMB3.1.1 only. SMB1 / CIFS is intentionally not
//!     supported (security policy).
//!   - **No AD-DC mode** — ksmbd is purely a file server;
//!     for Active Directory use the user-space Samba.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the ksmbd config (default
    /// `/etc/ksmbd/ksmbd.conf`).
    pub ksmbd_conf: PathBuf,
    /// SMB dialects ksmbd advertises. Default: SMB3.x only
    /// (SMB1 unsupported, SMB2.0/.1 generally disabled in
    /// modern deployments).
    #[serde(default = "default_dialects")]
    pub dialects: Vec<SmbDialect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmbDialect {
    Smb2,
    Smb21,
    Smb30,
    Smb302,
    Smb311,
}

fn default_dialects() -> Vec<SmbDialect> {
    vec![SmbDialect::Smb30, SmbDialect::Smb311]
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("ksmbd kernel module not loaded on `{server}`")]
    KernelModuleMissing { server: String },
    #[error("ksmbd.mountd userspace daemon not running on `{server}`")]
    MountdNotRunning { server: String },
    #[error("ksmbd.conf `{path}` parse error: {message}")]
    KsmbdConfParse { path: PathBuf, message: String },
    #[error("share `{share}` definition invalid: {message}")]
    ShareInvalid { share: String, message: String },
    #[error("requested feature `{feature}` not supported by ksmbd — switch to lnx-srv-smb-samba")]
    FeatureNotSupported { feature: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-smb-ksmbd",
    category: "fs",
    vendor: "lnx-srv-smb-ksmbd",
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
        let expect: Vec<SmbDialect> = vec![SmbDialect::Smb30, SmbDialect::Smb311];
        assert_eq!(default_dialects(), expect);
    }
}
