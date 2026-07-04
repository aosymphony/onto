//! # product-lnx-srv-webdav-nginx-dav
//!
//! Vendor: nginx project (F5). **`ngx_http_dav_module`** —
//! basic WebDAV in mainline nginx (PUT / DELETE / MKCOL /
//! COPY / MOVE). Full DAV class 2 (LOCK / UNLOCK / PROPFIND
//! / PROPPATCH) requires the third-party
//! **`nginx-dav-ext-module`**, typically built into a custom
//! nginx package or shipped via OpenResty. Sister to
//! [`product-lnx-srv-webdav-apache-mod-dav`] +
//! [`product-lnx-srv-webdav-lighttpd-dav`].
//!
//! Notable nginx DAV surface:
//!   - **`location` blocks** — `dav_methods PUT DELETE
//!     MKCOL COPY MOVE;` enables the basic verbs;
//!     `dav_ext_methods PROPFIND OPTIONS;` (third-party)
//!     enables class 2.
//!   - **`create_full_put_path on;` + `dav_access`** — file
//!     creation policy + per-class permission bits.
//!   - **No native lock store** — the third-party ext module
//!     carries an in-memory lock table (lost on reload);
//!     production deployments often pair with an external
//!     lock provider or accept best-effort locking.
//!   - **Auth** — `auth_basic` / `auth_request` (delegated
//!     to a backend), Kerberos via spnego-http-auth-nginx-
//!     module.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the nginx site / dav config (e.g.
    /// `/etc/nginx/sites-enabled/dav.conf`).
    pub dav_conf: PathBuf,
    /// Whether the third-party `nginx-dav-ext-module` is
    /// loaded (gives full class-2 DAV with PROPFIND / LOCK).
    #[serde(default)]
    pub dav_ext_loaded: bool,
}

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Server,
    fndn_asset::FsAttribute::NonPosix,
    fndn_asset::FsAttribute::General,
    fndn_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("nginx not running on `{server}`")]
    NginxNotRunning { server: String },
    #[error("ngx_http_dav_module not compiled into nginx")]
    DavModuleMissing,
    #[error("ngx_http_dav_ext_module required for `{operation}` but not loaded")]
    DavExtRequired { operation: String },
    #[error("DAV config `{path}` parse error: {message}")]
    ConfigParse { path: PathBuf, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-webdav-nginx-dav",
    category: "fs",
    vendor: "lnx-srv-webdav-nginx-dav",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
