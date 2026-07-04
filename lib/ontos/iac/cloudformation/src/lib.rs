//! # product-cloudformation
//!
//! Product-fndn crate for **AWS CloudFormation**. Discovery
//! operates against the regional CloudFormation API endpoints
//! (`cloudformation.<region>.amazonaws.com`).
//!
//! Auth is SigV4 with AWS credentials — represented here via
//! `HttpServiceAuth::Custom { kind_id: "aws_sigv4", params: {...} }`
//! or `HttpServiceAuth::Bearer` when using IAM Identity Center
//! tokens through the federated-credentials surface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS region — `us-east-1`, `eu-central-1`, etc. The crate
    /// builds the regional endpoint from this.
    pub region: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Restrict discovery to a specific AWS account, when the
    /// credentials span an organisation.
    #[serde(default)]
    pub account_id: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Stack,
    StackSet,
    ChangeSet,
    Template,
    Resource,
    StackPolicy,
    DriftDetection,
    Export,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Stack,
        Self::StackSet,
        Self::ChangeSet,
        Self::Template,
        Self::Resource,
        Self::StackPolicy,
        Self::DriftDetection,
        Self::Export,
    ];

    /// AWS API action name (the cfn SDK calls these as POST query-
    /// string verbs against the regional endpoint root).
    pub fn aws_action(&self) -> &'static str {
        match self {
            Self::Stack          => "DescribeStacks",
            Self::StackSet       => "ListStackSets",
            Self::ChangeSet      => "ListChangeSets",
            Self::Template       => "GetTemplate",
            Self::Resource       => "ListStackResources",
            Self::StackPolicy    => "GetStackPolicy",
            Self::DriftDetection => "DescribeStackResourceDrifts",
            Self::Export         => "ListExports",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Stack          => Some("Environment"),
            Self::StackSet       => Some("Group"),
            Self::ChangeSet      => Some("Plan"),
            Self::Template       => Some("Definition"),
            Self::Resource       => Some("Resource"),
            Self::StackPolicy    => Some("Policy"),
            Self::DriftDetection => Some("Drift"),
            Self::Export         => Some("Output"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("cloudformation transport: {0}")]
    Transport(String),
    #[error("cloudformation http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("aws auth rejected: {0}")]
    AuthRejected(String),
    #[error("aws throttled (retry after {retry_after_secs}s)")]
    Throttled { retry_after_secs: u32 },
    #[error("cloudformation payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_8() {
        assert_eq!(ObjectType::ALL.len(), 8);
    }

    #[test]
    fn stack_action_is_describe_stacks() {
        assert_eq!(ObjectType::Stack.aws_action(), "DescribeStacks");
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-iac-cloudformation",
    category: "iac",
    vendor: "cloudformation",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
