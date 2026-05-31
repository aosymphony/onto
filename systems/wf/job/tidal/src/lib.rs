//! # vendor-tidal
//!
//! Vendor-foundation crate for **Tidal Enterprise Scheduler**
//! (Redwood / HelpSystems / Fortra) — Java-based scheduler. REST
//! API at `/api/services/v1/*`.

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
    JobGroup, Job, JobRun, Calendar, Agent, AgentList, Queue,
    Variable, Event, FileEvent, Connection, Alert, BusinessPolicy,
    BpsCalendar,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::JobGroup, Self::Job, Self::JobRun, Self::Calendar,
        Self::Agent, Self::AgentList, Self::Queue, Self::Variable,
        Self::Event, Self::FileEvent, Self::Connection, Self::Alert,
        Self::BusinessPolicy, Self::BpsCalendar,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::JobGroup       => "api/services/v1/jobgroup",
            Self::Job            => "api/services/v1/job",
            Self::JobRun         => "api/services/v1/jobrun",
            Self::Calendar       => "api/services/v1/calendar",
            Self::Agent          => "api/services/v1/agent",
            Self::AgentList      => "api/services/v1/agentlist",
            Self::Queue          => "api/services/v1/queue",
            Self::Variable       => "api/services/v1/variable",
            Self::Event          => "api/services/v1/event",
            Self::FileEvent      => "api/services/v1/fileevent",
            Self::Connection     => "api/services/v1/connection",
            Self::Alert          => "api/services/v1/alert",
            Self::BusinessPolicy => "api/services/v1/businesspolicy",
            Self::BpsCalendar    => "api/services/v1/bpscalendar",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::JobGroup                                       => Some("Definition"),
            Self::Job                                            => Some("Task"),
            Self::JobRun                                         => Some("Run"),
            Self::Calendar | Self::BpsCalendar                   => Some("Calendar"),
            Self::Agent | Self::AgentList | Self::Queue
              | Self::BusinessPolicy                             => Some("Resource"),
            Self::Variable                                       => Some("Variable"),
            Self::Event | Self::FileEvent | Self::Alert          => Some("Event"),
            Self::Connection                                     => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("tidal transport: {0}")] Transport(String),
    #[error("tidal http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("tidal auth rejected: {0}")] AuthRejected(String),
}
