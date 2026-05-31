//! # product-pulumi
//!
//! Product-foundation crate for **Pulumi** (Pulumi Cloud SaaS or
//! self-hosted Pulumi Enterprise). REST is at
//! `<base>/api/...` — typically `api.pulumi.com`.
//!
//! Auth is a Pulumi access token via
//! `Authorization: token <token>` (resolves to
//! `HttpServiceAuth::Bearer` with the token-prefix handled in the
//! transport layer).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Pulumi backend host — `api.pulumi.com` for managed SaaS or
    /// the self-hosted Pulumi Enterprise hostname.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Optional org scope.
    #[serde(default)]
    pub organization: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization,
    Project,
    Stack,
    Resource,
    Update,
    Schedule,
    Webhook,
    Policy,
    Team,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization,
        Self::Project,
        Self::Stack,
        Self::Resource,
        Self::Update,
        Self::Schedule,
        Self::Webhook,
        Self::Policy,
        Self::Team,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "user/organizations",
            Self::Project      => "user/stacks", // proj inferred from stack list
            Self::Stack        => "stacks/{org}/{project}",
            Self::Resource     => "stacks/{org}/{project}/{stack}/export",
            Self::Update       => "stacks/{org}/{project}/{stack}/updates",
            Self::Schedule     => "preview/{org}/{project}/{stack}/deployments/schedules",
            Self::Webhook      => "orgs/{org}/hooks",
            Self::Policy       => "orgs/{org}/policygroups",
            Self::Team         => "orgs/{org}/teams",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Tenant"),
            Self::Project      => Some("Project"),
            Self::Stack        => Some("Environment"),
            Self::Resource     => Some("Resource"),
            Self::Update       => Some("Run"),
            Self::Schedule     => Some("Schedule"),
            Self::Webhook      => Some("Webhook"),
            Self::Policy       => Some("Policy"),
            Self::Team         => Some("Group"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("pulumi transport: {0}")]
    Transport(String),
    #[error("pulumi http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("pulumi auth rejected: {0}")]
    AuthRejected(String),
    #[error("pulumi payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_9() {
        assert_eq!(ObjectType::ALL.len(), 9);
    }
}
