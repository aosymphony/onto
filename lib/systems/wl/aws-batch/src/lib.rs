//! # product-aws-batch
//!
//! Vendor: AWS. **AWS Batch** — managed batch computing
//! that schedules containerised jobs onto EC2 / Fargate
//! / EKS compute environments. Cloud-managed equivalent
//! of an HPC scheduler in the AWS-native style — with
//! IAM auth, S3 input/output staging, CloudWatch
//! observability built in.
//!
//! Notable AWS Batch vocabulary:
//!   - **Job queue** — named submission target; routes
//!     jobs to one or more compute environments by
//!     priority.
//!   - **Compute environment** — pool of capacity
//!     (Managed EC2, Fargate, Spot, EKS); the autoscaler
//!     scales it 0 → max based on queue depth.
//!   - **Job definition** — declarative spec of a job
//!     (container image, vCPU / memory, environment,
//!     IAM role, retry strategy).
//!   - **Multi-node parallel jobs** — single submission
//!     spans N coordinated containers (MPI-style).
//!   - **Array jobs** — single submission expands to N
//!     similar jobs (parameter sweep).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    AccessKey {
        access_key_id_env: String,
        secret_access_key_env: String,
    },
    AssumeRole { role_arn: String },
    InstanceProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub aws_region: String,
    /// Job queue name (or ARN).
    pub job_queue: String,
    /// Compute environment name (or ARN). One job queue
    /// can target multiple compute environments by
    /// priority — this is the operator's preferred /
    /// audit-tracked one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compute_environment: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS Batch API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("job queue `{job_queue}` not found in `{aws_region}`")]
    JobQueueNotFound {
        aws_region: String,
        job_queue: String,
    },
    #[error("compute environment `{compute_environment}` is DISABLED — job submission rejected")]
    ComputeEnvDisabled { compute_environment: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-aws-batch",
    category: "wl",
    vendor: "aws-batch",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::WorkloadManageable],
    actions: &[iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::ManageWorkload],
    links: &[],
}}
