//! # vendor-flux
//!
//! Vendor-foundation crate for **Flux Scheduler** (Flux Corporation) —
//! Java-based file-transfer and workflow scheduler. REST API at
//! `/flux/rest/v1/*`.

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
    Flowchart, Action, FlowRun, Calendar, Agent,
    Variable, Trigger, Connection,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flowchart, Self::Action, Self::FlowRun, Self::Calendar,
        Self::Agent, Self::Variable, Self::Trigger, Self::Connection,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flowchart   => "flux/rest/v1/flowchart",
            Self::Action      => "flux/rest/v1/action",
            Self::FlowRun     => "flux/rest/v1/flowrun",
            Self::Calendar    => "flux/rest/v1/calendar",
            Self::Agent       => "flux/rest/v1/agent",
            Self::Variable    => "flux/rest/v1/variable",
            Self::Trigger     => "flux/rest/v1/trigger",
            Self::Connection  => "flux/rest/v1/connection",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flowchart   => Some("Definition"),
            Self::Action      => Some("Task"),
            Self::FlowRun     => Some("Run"),
            Self::Calendar    => Some("Calendar"),
            Self::Agent       => Some("Resource"),
            Self::Variable    => Some("Variable"),
            Self::Trigger     => Some("Event"),
            Self::Connection  => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("flux transport: {0}")] Transport(String),
    #[error("flux http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("flux auth rejected: {0}")] AuthRejected(String),
}
