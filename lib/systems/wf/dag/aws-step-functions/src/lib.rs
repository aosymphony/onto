//! # product-aws-step-functions
//!
//! Vendor-fndn crate for **AWS Step Functions** — AWS's serverless
//! workflow service. A workflow is a STATE MACHINE written in the
//! Amazon States Language (ASL, JSON; YAML in the console / SAM).
//!
//! API: the AWS JSON 1.0 protocol — every call is a `POST /` to
//! `https://states.<region>.amazonaws.com/` with
//! `X-Amz-Target: AWSStepFunctions.<Action>` and
//! `Content-Type: application/x-amz-json-1.0` (`ListStateMachines`,
//! `DescribeStateMachine`, `CreateStateMachine`, `UpdateStateMachine`,
//! `ListActivities`, `ListExecutions`). `endpoint_url` overrides the
//! regional host (LocalStack, a VPC endpoint, tests).
//!
//! Auth: AWS SigV4 with IAM credentials — the same carrier convention as
//! MWAA / CloudFormation: `HttpServiceAuth::ApiKey { key }` (empty = the
//! ambient AWS credential chain, else `AKID:secret`) or
//! `HttpServiceAuth::Custom { kind_id: "aws_sigv4", .. }`; the HTTP runner
//! signs the request named by the `X-AO-Aws-Sigv4: <region>:states`
//! pseudoheader.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

/// The SigV4 signing name of Step Functions.
pub const SIGNING_NAME: &str = "states";
/// The X-Amz-Target prefix of the Step Functions actions.
pub const TARGET_PREFIX: &str = "AWSStepFunctions";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS region (e.g. `eu-central-1`).
    pub region: String,
    /// AWS account id — optional (in the ARNs the API returns).
    #[serde(default)]
    pub account_id: Option<String>,
    /// Endpoint override (`http://localhost:4566` for LocalStack); empty =
    /// `https://states.<region>.amazonaws.com`.
    #[serde(default)]
    pub endpoint_url: Option<String>,
    /// The IAM role new state machines run as (CreateStateMachine
    /// `roleArn`) when a record does not name one.
    #[serde(default)]
    pub role_arn: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

impl Config {
    /// The endpoint every call is POSTed to.
    pub fn endpoint(&self) -> String {
        match self.endpoint_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(e) => e.trim_end_matches('/').to_string(),
            None => format!("https://states.{}.amazonaws.com", self.region),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// A state machine (its ASL definition).
    StateMachine,
    /// An activity (a worker-polled task).
    Activity,
    /// An execution of a state machine.
    Execution,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[Self::StateMachine, Self::Activity, Self::Execution];

    /// The list action (POST with X-Amz-Target = "AWSStepFunctions.<Action>").
    pub fn action_name(&self) -> &'static str {
        match self {
            Self::StateMachine => "ListStateMachines",
            Self::Activity => "ListActivities",
            Self::Execution => "ListExecutions",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::StateMachine => Some("Definition"),
            Self::Activity => Some("Definition"),
            Self::Execution => Some("Run"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("step functions transport: {0}")] Transport(String),
    #[error("step functions http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("step functions auth rejected: {0}")] AuthRejected(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-aws-step-functions",
    category: "wf",
    vendor: "aws-step-functions",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    use super::*;
    #[test]
    fn defaults_hold() {
        assert_eq!(default_timeout_secs(), 30);
        assert_eq!(default_page_size(), 100);
    }
    #[test]
    fn the_endpoint_is_regional_unless_overridden() {
        let mut c: Config = serde_json::from_str(r#"{"region":"eu-central-1","auth":{"kind":"api_key","key":""}}"#).unwrap();
        assert_eq!(c.endpoint(), "https://states.eu-central-1.amazonaws.com");
        c.endpoint_url = Some("http://localhost:4566/".into());
        assert_eq!(c.endpoint(), "http://localhost:4566");
    }
}

#[cfg(test)]
mod mapping_pins {
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::StateMachine.action_name(), "ListStateMachines");
        assert_eq!(ObjectType::Activity.action_name(), "ListActivities");
        assert_eq!(ObjectType::Execution.action_name(), "ListExecutions");
        assert_eq!(ObjectType::StateMachine.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Activity.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Execution.asset_kind(), Some("Run"));
    }
}
