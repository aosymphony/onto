//! # product-lnx-clt-webdav
//!
//! Vendor: open standard (RFC 4918, IETF 2007). WebDAV
//! **client** — the mount-side. WebDAV is HTTP + extension
//! verbs (PROPFIND, MKCOL, COPY, MOVE, LOCK, UNLOCK) so
//! the wire is plain HTTP/HTTPS and the auth surface is the
//! HTTP auth surface (Basic, Digest, Bearer, OAuth2,
//! cookie-session, mTLS). Implementations:
//!   - Linux **davfs2** (FUSE), **fusedav**, GVfs / KIO,
//!   - macOS WebDAV native (`mount_webdav`),
//!   - Windows WebClient service ("Map Network Drive" to
//!     a `https://` URL).
//!
//! Sister to [`product-lnx-srv-webdav`].

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// WebDAV collection URL — e.g.
    /// `https://files.example.com/dav/users/alice/`.
    pub url: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// HTTP auth (Basic / Digest / Bearer / OAuth2 / mTLS /
    /// cookie). Reuses the canonical asset vocabulary.
    pub auth: HttpServiceAuth,
}

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Client,
    foundation_asset::FsAttribute::NonPosix,
    foundation_asset::FsAttribute::General,
    foundation_asset::FsAttribute::Lnx,
    foundation_asset::FsAttribute::Mac,
    foundation_asset::FsAttribute::Win,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount.davfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("server `{url}` unreachable / TLS handshake failed: {message}")]
    ServerUnreachable { url: String, message: String },
    #[error("HTTP {status} from server: {message}")]
    HttpError { status: u16, message: String },
    #[error("auth failed: {0}")]
    Auth(String),
    #[error("server does not advertise DAV class 1 / 2 in OPTIONS response")]
    NotWebdav,
    #[error("malformed config: {0}")]
    Config(String),
}
