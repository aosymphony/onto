//! # product-hpe-srv-lustre
//!
//! Vendor: HPE (post-2019 Cray acquisition). The HPE Cray
//! **ClusterStor** Lustre server side — Cray's branded
//! Lustre server stack + CSSM (ClusterStor System Manager)
//! orchestration overlay. Sister to
//! [`product-hpe-clt-lustre`] and to
//! [`product-hpe-lustre-appliance`] (the ClusterStor E1000 /
//! Cray storage hardware appliance).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub fsname: String,
    pub mgs_nid: String,
    /// ClusterStor System Manager (CSSM) endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cssm_endpoint: Option<String>,
    /// SSH endpoint for cluster admin operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_endpoint: Option<String>,
}

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Tiering,
    foundation_asset::FsAttribute::Hpc,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lctl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LctlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("MGS unreachable at `{mgs_nid}`")]
    MgsUnreachable { mgs_nid: String },
    #[error("CSSM endpoint unreachable: {0}")]
    CssmUnreachable(String),
    #[error("HSM agent failed: {message}")]
    HsmAgent { message: String },
    #[error("OST `{ost}` offline / read-only")]
    OstOffline { ost: String },
    #[error("malformed config: {0}")]
    Config(String),
}
