//! # product-lnx-srv-webdav-apache-mod-dav
//!
//! Vendor: Apache Software Fndn. **Apache `mod_dav`**
//! + `mod_dav_fs` — the original WebDAV server (RFC 2518
//! co-author Greg Stein). Ships with `httpd`. Sister to
//! [`product-lnx-srv-webdav-nginx-dav`] and
//! [`product-lnx-srv-webdav-lighttpd-dav`] +
//! [`product-lnx-clt-webdav`].
//!
//! Notable Apache mod_dav surface:
//!   - **DAV Lock DB** — file-locking persistence; default
//!     `/var/lib/dav/lockdb` (Debian) or per-vhost
//!     `DavLockDB` directive.
//!   - **`<Location>` blocks** — `Dav On` enables DAV verbs
//!     for a given URL space. Per-block `AuthType` /
//!     `Require` controls Basic / Digest / Kerberos /
//!     LDAP-bind auth.
//!   - **DAV providers** — `Dav On` (alias for `Dav fs` —
//!     the filesystem provider). Subversion ships
//!     `Dav svn` for SVN-over-HTTP.
//!   - **DAV class 1 + class 2** — class 1 = read/write
//!     methods; class 2 = lock/unlock. mod_dav advertises
//!     both in the OPTIONS response.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the httpd config that enables DAV (e.g.
    /// `/etc/apache2/mods-enabled/dav_fs.conf`,
    /// `/etc/httpd/conf.d/dav.conf`).
    pub dav_conf: PathBuf,
    /// Path to the DAV lock database (`DavLockDB` directive;
    /// default `/var/lib/dav/lockdb`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_db: Option<PathBuf>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("httpd not running on `{server}`")]
    HttpdNotRunning { server: String },
    #[error("mod_dav / mod_dav_fs not loaded")]
    ModDavMissing,
    #[error("DAV lock DB `{path}` inaccessible: {message}")]
    LockDb { path: PathBuf, message: String },
    #[error("DAV config `{path}` parse error: {message}")]
    ConfigParse { path: PathBuf, message: String },
    #[error("collection `{path}` not exposed by any `<Location>` block")]
    CollectionNotExposed { path: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-webdav-apache-mod-dav",
    category: "fs",
    vendor: "lnx-srv-webdav-apache-mod-dav",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
