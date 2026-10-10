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

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::NonPosix,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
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
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
