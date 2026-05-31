//! # product-tungsten
//!
//! Vendor: Tungsten Automation (formerly Kofax; renamed mid-2024).
//! Tungsten RPA covers the former Kofax RPA platform plus the IDP
//! and process-orchestration components from Kofax TotalAgility.
//!
//! REST API: Tungsten Process Director / RoboticAutomation at
//! `<base>/Kofax/RoboticAutomation/...` (the old path is preserved
//! for backwards compatibility post-rebrand). Auth: Basic or Bearer
//! depending on deployment topology.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Tungsten platform base URL.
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
    /// RPA bot / robot definition (= RoboServer "robot" file).
    RpaBot,
    /// Process — composition of bots into a workflow.
    RpaProcess,
    /// Job — run instance of a process.
    RpaJob,
    /// Machine — RoboServer / RoboFarm execution node.
    RpaMachine,
    /// Queue — work-item queue routed to bots.
    Queue,
    /// Schedule definition.
    Schedule,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::RpaBot, Self::RpaProcess, Self::RpaJob,
        Self::RpaMachine, Self::Queue, Self::Schedule,
    ];

    /// Path under `<base>/Kofax/RoboticAutomation/`.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::RpaBot     => "Kofax/RoboticAutomation/bots",
            Self::RpaProcess => "Kofax/RoboticAutomation/processes",
            Self::RpaJob     => "Kofax/RoboticAutomation/jobs",
            Self::RpaMachine => "Kofax/RoboticAutomation/machines",
            Self::Queue      => "Kofax/RoboticAutomation/queues",
            Self::Schedule   => "Kofax/RoboticAutomation/schedules",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::RpaBot     => Some("Agent"),
            Self::RpaProcess => Some("Definition"),
            Self::RpaJob     => Some("Run"),
            Self::RpaMachine => Some("Node"),
            Self::Queue      => Some("Queue"),
            Self::Schedule   => Some("Calendar"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")] Transport(String),
    #[error("http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("auth: {0}")] Auth(String),
    #[error("schema: {0}")] Schema(String),
}
