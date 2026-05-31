//! # product-puppet
//!
//! Product-foundation crate for **Perforce Puppet Enterprise**.
//! Discovery spans three distinct API surfaces on the PE host:
//! Classifier (`/classifier-api/v1/`), PuppetDB (`/pdb/query/v4/`),
//! and Orchestrator (`/orchestrator/v1/`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Node, NodeGroup, Environment, PuppetClass,
    Report, HieraData, OrchestratorJob,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Node, Self::NodeGroup, Self::Environment, Self::PuppetClass,
        Self::Report, Self::HieraData, Self::OrchestratorJob,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Node             => "pdb/query/v4/nodes",
            Self::NodeGroup        => "classifier-api/v1/groups",
            Self::Environment      => "pdb/query/v4/environments",
            Self::PuppetClass      => "classifier-api/v1/classes",
            Self::Report           => "pdb/query/v4/reports",
            Self::HieraData        => "pdb/query/v4/facts",
            Self::OrchestratorJob  => "orchestrator/v1/jobs",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Node             => Some("Server"),
            Self::NodeGroup        => Some("Group"),
            Self::Environment      => Some("Environment"),
            Self::PuppetClass      => Some("Definition"),
            Self::Report           => Some("Run"),
            Self::HieraData        => Some("Config"),
            Self::OrchestratorJob  => Some("Job"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("puppet transport: {0}")]
    Transport(String),
    #[error("puppet http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("puppet auth rejected: {0}")]
    AuthRejected(String),
    #[error("puppet payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_7() { assert_eq!(ObjectType::ALL.len(), 7); }
}
