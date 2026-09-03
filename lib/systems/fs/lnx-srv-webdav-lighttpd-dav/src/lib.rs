//! # product-lnx-srv-webdav-lighttpd-dav
//!
//! Vendor: lighttpd project. **`mod_webdav`** — full DAV
//! class 1 + class 2 implementation in lighttpd. Uses an
//! SQLite database for the property + lock stores. Sister
//! to [`product-lnx-srv-webdav-apache-mod-dav`] +
//! [`product-lnx-srv-webdav-nginx-dav`].
//!
//! Notable lighttpd mod_webdav surface:
//!   - **`webdav.activate = "enable"`** in a `$HTTP["url"]
//!     =~ "^/dav/"` block scopes DAV to a URL prefix.
//!   - **`webdav.sqlite-db-name`** — single SQLite file
//!     stores props + locks. Per-vhost or per-site.
//!   - **`webdav.opts`** — comma-separated tweaks
//!     (`deprecated-unsafe-partial-put-compat`, …).
//!   - Auth via `mod_auth` (Basic / Digest / LDAP).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the lighttpd config that enables DAV (e.g.
    /// `/etc/lighttpd/conf-enabled/10-dav.conf`).
    pub dav_conf: PathBuf,
    /// Path to the SQLite db that holds DAV props + locks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sqlite_db: Option<PathBuf>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lighttpd not running on `{server}`")]
    LighttpdNotRunning { server: String },
    #[error("mod_webdav not loaded")]
    ModWebdavMissing,
    #[error("DAV SQLite db `{path}` inaccessible: {message}")]
    SqliteDb { path: PathBuf, message: String },
    #[error("DAV config `{path}` parse error: {message}")]
    ConfigParse { path: PathBuf, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-webdav-lighttpd-dav",
    category: "fs",
    vendor: "lnx-srv-webdav-lighttpd-dav",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
