//! # product-ibm-rpa
//!
//! Vendor: IBM. IBM Robotic Process Automation is the rebrand of
//! WDG Automation, a Brazilian RPA vendor IBM acquired in mid-2020.
//! Marketed as part of IBM's "automation foundation" alongside IBM
//! Cloud Pak for Business Automation.
//!
//! REST API: IBM RPA Server at `<base>/v1.0/...`. Auth: Bearer token
//! obtained via `/v1.0/account/authenticate` (username + password +
//! tenant). The discoverer accepts a pre-issued access token.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// IBM RPA server base URL.
    pub base_url: String,
    /// IBM RPA tenant code (required for the authenticate endpoint;
    /// optional once a Bearer token is in hand).
    #[serde(default)]
    pub tenant_code: Option<String>,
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
    /// Project — top-level container for bot definitions.
    Project,
    /// Bot definition (Wal script).
    Bot,
    /// Execution of a bot.
    BotRun,
    /// Schedule binding a bot to a trigger.
    Schedule,
    /// Trigger (event-based).
    Trigger,
    /// Tenant — multi-tenant boundary.
    Tenant,
    /// Resource — credential / connection / asset.
    Resource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Project, Self::Bot, Self::BotRun,
        Self::Schedule, Self::Trigger, Self::Tenant, Self::Resource,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Project  => Some("Scope"),
            Self::Bot      => Some("Definition"),
            Self::BotRun   => Some("Run"),
            Self::Schedule => Some("Calendar"),
            Self::Trigger  => Some("Event"),
            Self::Tenant   => Some("Scope"),
            Self::Resource => Some("Connection"),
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
