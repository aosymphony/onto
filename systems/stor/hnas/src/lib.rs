//! # product-hnas
//!
//! Vendor: Hitachi (originally BlueArc, acquired by Hitachi Data
//! Systems in 2011 and folded into Hitachi Vantara). Product-
//! foundation crate for **Hitachi NAS** (HNAS / BlueArc Titan / Mercury
//! / SiliconFS). Discovery uses the SSC CLI. Connection profile is
//! the standard host/port/user/password shape; vendor-specific knobs
//! ride in `options`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub host: String,
    pub vendor: String,
    pub capabilities: Vec<DiscoveredCapability>,
    pub raw_objects: Vec<DiscoveredObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredCapability {
    pub name: String,
    pub description: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredObject {
    pub object_type: String,
    pub name: String,
    pub properties: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("SSC CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`foundation_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[foundation_asset::StorAttribute] = &[
    foundation_asset::StorAttribute::File,
    foundation_asset::StorAttribute::Appliance,
    foundation_asset::StorAttribute::Enterprise,
];
