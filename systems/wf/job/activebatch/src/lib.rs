//! # vendor-activebatch
//!
//! Vendor-foundation crate for **HelpSystems / Fortra ActiveBatch** —
//! a Windows-centric workload automation platform. REST API at
//! `/api/v1/*`.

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
    Plan, Job, JobInstance, Schedule, Calendar, Queue, ExecutionAgent,
    Variable, Trigger, FileTrigger, Credential, ConnectionProfile, Alert, Template,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Plan, Self::Job, Self::JobInstance, Self::Schedule, Self::Calendar,
        Self::Queue, Self::ExecutionAgent, Self::Variable, Self::Trigger,
        Self::FileTrigger, Self::Credential, Self::ConnectionProfile,
        Self::Alert, Self::Template,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Plan              => "api/v1/plan",
            Self::Job               => "api/v1/job",
            Self::JobInstance       => "api/v1/jobinstance",
            Self::Schedule          => "api/v1/schedule",
            Self::Calendar          => "api/v1/calendar",
            Self::Queue             => "api/v1/queue",
            Self::ExecutionAgent    => "api/v1/executionagent",
            Self::Variable          => "api/v1/variable",
            Self::Trigger           => "api/v1/trigger",
            Self::FileTrigger       => "api/v1/filetrigger",
            Self::Credential        => "api/v1/credential",
            Self::ConnectionProfile => "api/v1/connectionprofile",
            Self::Alert             => "api/v1/alert",
            Self::Template          => "api/v1/template",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Plan                                              => Some("Definition"),
            Self::Job                                               => Some("Task"),
            Self::JobInstance                                       => Some("Run"),
            Self::Schedule | Self::Calendar                         => Some("Calendar"),
            Self::Queue | Self::ExecutionAgent                      => Some("Resource"),
            Self::Variable                                          => Some("Variable"),
            Self::Trigger | Self::FileTrigger | Self::Alert         => Some("Event"),
            Self::Credential | Self::ConnectionProfile              => Some("Connection"),
            Self::Template                                          => Some("Script"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("activebatch transport: {0}")] Transport(String),
    #[error("activebatch http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("activebatch auth rejected: {0}")] AuthRejected(String),
}
