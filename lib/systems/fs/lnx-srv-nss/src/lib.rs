//! # product-lnx-srv-nss
//!
//! Vendor: OpenText (acquired Micro Focus, which acquired Novell).
//! Product-fndn crate for **Novell Storage Services (NSS)** —
//! the filesystem on Novell **Open Enterprise Server (OES)**, the
//! modern Linux-based successor to NetWare. Distinct from POSIX
//! filesystems because of:
//!
//!   - **Trustee model** — access control by trustee assignments
//!     stored in NSS metadata, not POSIX ACLs. Resolved against
//!     **eDirectory** (Novell's LDAP-style directory service).
//!   - **Inherited Rights Filters (IRFs)** — per-file/folder
//!     mask that restricts trustee inheritance.
//!   - **NSS-specific flags** — Don't-migrate, Compress,
//!     Immediate-compress, Migrated, Copy-inhibit,
//!     Delete-inhibit, Rename-inhibit, Execute-only,
//!     Don't-suballocate. Surfaced via vendor-specific xattrs
//!     with poorly-documented binary format.
//!
//! Wire access:
//!   - Native NCP via the Linux `ncpfs` kernel client (removed
//!     upstream in 4.17 / 2018) or the proprietary `novfs` client
//!     shipped with OES.
//!   - Userspace SMB/CIFS bridge (the modern fallback after
//!     `ncpfs` removal).
//!
//! Customer base: German public-sector / education / healthcare
//! installations that standardised on Novell in the 1990s-2000s
//! and never migrated; OES remains under active OpenText support.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// OES server hostname (where NSS volumes are hosted).
    pub oes_server: String,
    /// NSS volume names to inspect. Empty = all visible volumes
    /// on the OES server.
    #[serde(default)]
    pub volumes: Vec<String>,
    /// eDirectory context (e.g. `O=ACME`, `OU=DE.O=ACME`).
    /// Required for resolving trustee assignments to user / group
    /// identities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edirectory_context: Option<String>,
    /// Wire access path. Defaults to NCP via the ncpfs / novfs
    /// kernel client; switch to Cifs when running against an
    /// OES SMB bridge (the modern fallback after ncpfs was
    /// removed from upstream Linux in 4.17).
    #[serde(default)]
    pub access: AccessPath,
}

/// How AO talks to the OES server. Affects the trustee /
/// xattr surface that the discoverer can rely on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessPath {
    /// NCP via `ncpfs` (kernel ≤4.17) or `novfs` (vendor
    /// kernel module shipped with OES). Native trustee + IRF
    /// surface.
    #[default]
    Ncp,
    /// SMB / CIFS bridge. Trustees and IRFs are flattened into
    /// NT-style ACLs by the OES SMB layer; some NSS-specific
    /// flag detail is lost.
    Cifs,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::InheritedRightsFilters,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("NCP / novfs error: {0}")]
    Ncp(String),
    #[error("CIFS bridge error: {0}")]
    Cifs(String),
    #[error("eDirectory lookup failed: {0}")]
    EDirectory(String),
    #[error("trustee parse error on {path}: {message}")]
    TrusteeParse { path: String, message: String },
    #[error("inherited rights filter parse error on {path}: {message}")]
    IrfParse { path: String, message: String },
    #[error("NSS xattr decode failed for {attr} on {path}: {message}")]
    XattrDecode {
        attr: String,
        path: String,
        message: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-nss",
    category: "fs",
    vendor: "lnx-srv-nss",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
