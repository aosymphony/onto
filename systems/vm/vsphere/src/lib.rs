//! # product-vsphere
//!
//! Vendor: Broadcom (formerly VMware). Product-foundation crate
//! for VMware vSphere / vCenter — REST API at `/api/vcenter/*`.
//! Native auth is Basic for session creation, then bearer session
//! token; `Auth::Basic` is the most common starting state.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// vCenter base URL — e.g. `https://vcenter.example.com`.
    pub base_url: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("auth: {0}")]
    Auth(String),
    #[error("transport ({0}): {1}")]
    Transport(String, String),
    #[error("vCenter API ({phase}): status={status}, body={body}")]
    Api { phase: String, status: u16, body: String },
    #[error("parse ({0}): {1}")]
    Parse(String, String),
    #[error("json ({0}): {1}")]
    Json(String, String),
}
