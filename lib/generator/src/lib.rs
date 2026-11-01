//! # onto-generator — the generator (Stage-1 of the Claude-compiler)
//!
//! Turns a **goal** (an operation over a set of ontology endpoints) into a
//! deterministic **logical workflow** — a DAG of `aoex` steps — by consulting
//! the symbolic ontology registry: each endpoint's declared capabilities and
//! actions decide which steps and flags are emitted.
//!
//! This is the *deterministic core* of the "Claude is a compiler" model: for
//! structured goals it produces the workflow directly from the ontology, with
//! **no LLM** at all; Claude produces the *same shape* of artifact for
//! open-ended goals. Either way the output is deterministic and runs with no
//! live model (see the pack/unpack substrate).
//!
//! The ontology drives correctness: a snapshot+snapdiff-capable array
//! (`netapp-ontap`) gets `--snapshot --delta`; an immutable CAS archive
//! (`dell-centera`, refined to *not* support either) correctly gets a full
//! pack with neither — purely from its registered capabilities.
//!
//! `onto-registry` is a dependency so the 304 ontos are link-collected and the
//! registry is populated.

// Force-link onto-registry so all 304 ontos are pulled into the link graph and
// the inventory registry is populated.
extern crate onto_registry as _;

use std::collections::BTreeMap;

use iasf_entity::KnownAction;
use onto_core::OntosType;

/// What the operator wants done. backup/archive/restore/migration are the
/// higher-level verbs; they compose pack/unpack (archive = pack + retention).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Pack,
    Unpack,
    Backup,
    Archive,
    Restore,
}

impl Operation {
    /// The substrate primitive this verb compiles down to.
    fn primitive(self) -> Primitive {
        match self {
            Operation::Pack | Operation::Backup | Operation::Archive => Primitive::Pack,
            Operation::Unpack | Operation::Restore => Primitive::Unpack,
        }
    }
    fn retained(self) -> bool {
        matches!(self, Operation::Archive)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Primitive {
    Pack,
    Unpack,
}

/// The goal to compile.
#[derive(Debug, Clone)]
pub struct GenRequest {
    pub operation: Operation,
    /// ontos ids, e.g. `["ontos-stor-netapp-ontap"]`.
    pub endpoints: Vec<String>,
    /// store-medium target for pack (or data target for unpack).
    pub target: String,
    /// request an incremental run (uses snap-diff where the endpoint supports it).
    pub incremental: bool,
}

/// One node of the logical workflow.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: String,
    pub command: String,
    pub depends_on: Vec<String>,
    pub est_duration: u64,
    pub demand: BTreeMap<String, f64>,
}

/// The compiled logical workflow (target-agnostic; incarnate to ao-wfen YAML,
/// shell, Control-M, … downstream).
#[derive(Debug, Clone, PartialEq)]
pub struct LogicalWorkflow {
    pub name: String,
    pub steps: Vec<Step>,
    /// Notes a generator/Claude would surface (e.g. capability fallbacks).
    pub notes: Vec<String>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum GenError {
    #[error("unknown endpoint: {0}")]
    UnknownEndpoint(String),
    #[error("operation {op} not applicable to {endpoint}: {reason}")]
    NotApplicable { endpoint: String, op: String, reason: String },
}

fn demand() -> BTreeMap<String, f64> {
    [("cpu".to_string(), 1.0), ("io".to_string(), 1.0)].into_iter().collect()
}

/// Compile a goal into a logical workflow, capability-gated by the ontology.
pub fn generate(req: &GenRequest) -> Result<LogicalWorkflow, GenError> {
    let mut steps = Vec::new();
    let mut notes = Vec::new();
    let prim = req.operation.primitive();

    for id in &req.endpoints {
        let o: &OntosType = onto_core::get(id).ok_or_else(|| GenError::UnknownEndpoint(id.clone()))?;
        let vendor = o.vendor;

        match prim {
            Primitive::Pack => {
                if !o.actions.contains(&KnownAction::Pack) {
                    return Err(GenError::NotApplicable {
                        endpoint: id.clone(),
                        op: format!("{:?}", req.operation),
                        reason: "endpoint is not packable (no Pack action)".into(),
                    });
                }
                // THE MODE IS REQUIRED AND IT NAMES THE CARD (user-ruled
                // 2026-09-25): `--mode full|delta` selects `pack-<mode>.yaml`,
                // so it cannot be left implicit. This generator also emitted
                // `--delta`, which pkmg has never accepted as a flag — the
                // mode has always been a value of `--mode`. A generated
                // command has to be one that runs.
                let incremental = req.incremental && o.actions.contains(&KnownAction::SnapDiff);
                let mut cmd = format!(
                    "aoex pkmg pack --mode {} --source {vendor} --target {}",
                    if incremental { "delta" } else { "full" },
                    req.target
                );
                if o.actions.contains(&KnownAction::Snapshot) {
                    cmd.push_str(" --snapshot");
                }
                if req.incremental && !incremental {
                    notes.push(format!(
                        "{id}: incremental requested but no snap-diff — a full pack instead"
                    ));
                }
                if req.operation.retained() {
                    cmd.push_str(" --retention");
                }
                steps.push(Step {
                    id: format!("pack-{vendor}"),
                    command: cmd,
                    depends_on: vec![],
                    est_duration: 100,
                    demand: demand(),
                });
            }
            Primitive::Unpack => {
                if !o.actions.contains(&KnownAction::Unpack) {
                    return Err(GenError::NotApplicable {
                        endpoint: id.clone(),
                        op: format!("{:?}", req.operation),
                        reason: "endpoint is not unpackable (no Unpack action)".into(),
                    });
                }
                steps.push(Step {
                    id: format!("unpack-{vendor}"),
                    command: format!(
                        "aoex pkmg unpack --source {} --target {vendor}",
                        req.target
                    ),
                    depends_on: vec![],
                    est_duration: 100,
                    demand: demand(),
                });
            }
        }
    }

    let name = format!(
        "{}-{}-endpoints",
        format!("{:?}", req.operation).to_lowercase(),
        req.endpoints.len()
    );
    Ok(LogicalWorkflow { name, steps, notes })
}

/// Incarnate the logical workflow as ao-wfen DAG YAML (the reference target).
pub fn to_wfen_yaml(wf: &LogicalWorkflow) -> String {
    let mut out = String::new();
    out.push_str("wfkind: dag\n");
    out.push_str(&format!("name: {}\n", wf.name));
    out.push_str("nodes:\n");
    for s in &wf.steps {
        out.push_str(&format!("  - id: {}\n", s.id));
        out.push_str("    action:\n");
        out.push_str("      type: command\n");
        out.push_str(&format!("      command: {}\n", s.command));
    }
    out.push_str("edges:\n");
    for s in &wf.steps {
        for d in &s.depends_on {
            out.push_str(&format!("  - from: {d}\n    to: {}\n    guard:\n      kind: on_success\n", s.id));
        }
    }
    out
}

// ─── wiring: generator (workflow planner) → workload planner ───
//
// The generator is the *workflow* planner — it decides what runs in what
// order. The *workload* planner (`wfen_lib_planner`) decides where each task
// runs. A generated `LogicalWorkflow` is a workflow (DAG special case), so it
// maps directly onto the workload planner's `Workflow`.

/// Project the logical workflow onto the workload planner's `Workflow`.
pub fn to_workload_workflow(wf: &LogicalWorkflow) -> wfen_lib_planner::Workflow {
    let tasks = wf
        .steps
        .iter()
        .map(|s| wfen_lib_planner::Task {
            id: s.id.clone(),
            est_duration: s.est_duration,
            demand: s.demand.clone(),
        })
        .collect();
    let edges = wf
        .steps
        .iter()
        .flat_map(|s| s.depends_on.iter().map(move |d| (d.clone(), s.id.clone())))
        .collect();
    wfen_lib_planner::Workflow { tasks, edges }
}

/// Compile a goal **and** plan its workload: generate the workflow, then
/// schedule it onto `nodes` with the deterministic workload planner.
pub fn generate_and_schedule(
    req: &GenRequest,
    nodes: &[wfen_lib_planner::Node],
    objective: wfen_lib_planner::Objective,
) -> Result<(LogicalWorkflow, wfen_lib_planner::Schedule), GenError> {
    use wfen_lib_planner::Planner;
    let wf = generate(req)?;
    // The workflow is a valid DAG by construction, so planning cannot fail here.
    let sched = wfen_lib_planner::ListScheduler
        .plan(&to_workload_workflow(&wf), nodes, objective)
        .expect("generated workflow is a schedulable DAG");
    Ok((wf, sched))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(op: Operation, eps: &[&str], inc: bool) -> GenRequest {
        GenRequest {
            operation: op,
            endpoints: eps.iter().map(|s| s.to_string()).collect(),
            target: "tape".into(),
            incremental: inc,
        }
    }

    #[test]
    fn snapdiff_array_gets_snapshot_and_delta() {
        let wf = generate(&req(Operation::Backup, &["ontos-stor-netapp-ontap"], true)).unwrap();
        let cmd = &wf.steps[0].command;
        assert!(cmd.contains("--snapshot"), "ontap snapshots: {cmd}");
        // the mode is a VALUE of `--mode`, never a `--delta` flag of its own —
        // the old assertion passed on a command pkmg would have rejected
        assert!(cmd.contains("--mode delta"), "ontap snapdiff: {cmd}");
        assert!(wf.notes.is_empty());
    }

    #[test]
    fn cas_archive_gets_neither_snapshot_nor_delta() {
        // dell-centera was refined to support neither snapshot nor snapdiff.
        let wf = generate(&req(Operation::Backup, &["ontos-stor-dell-centera"], true)).unwrap();
        let cmd = &wf.steps[0].command;
        assert!(!cmd.contains("--snapshot"), "centera has no snapshot: {cmd}");
        assert!(!cmd.contains("--delta"), "centera has no snapdiff: {cmd}");
        assert!(wf.notes.iter().any(|n| n.contains("no snap-diff")), "should note the fallback");
    }

    #[test]
    fn block_array_snapshots_but_no_delta() {
        let wf = generate(&req(Operation::Pack, &["ontos-stor-pure-flasharray"], true)).unwrap();
        let cmd = &wf.steps[0].command;
        assert!(cmd.contains("--snapshot"));
        assert!(!cmd.contains("--delta"), "block array: changed-block, not snapdiff: {cmd}");
    }

    #[test]
    fn archive_adds_retention() {
        let wf = generate(&req(Operation::Archive, &["ontos-stor-netapp-ontap"], false)).unwrap();
        assert!(wf.steps[0].command.contains("--retention"));
    }

    #[test]
    fn multiple_endpoints_are_independent_parallel_steps() {
        let wf = generate(&req(
            Operation::Pack,
            &["ontos-stor-netapp-ontap", "ontos-stor-qumulo"],
            false,
        ))
        .unwrap();
        assert_eq!(wf.steps.len(), 2);
        assert!(wf.steps.iter().all(|s| s.depends_on.is_empty()), "one chain per endpoint, parallel");
    }

    #[test]
    fn unknown_endpoint_errors() {
        assert_eq!(
            generate(&req(Operation::Pack, &["ontos-stor-nope"], false)),
            Err(GenError::UnknownEndpoint("ontos-stor-nope".into()))
        );
    }

    #[test]
    fn non_packable_endpoint_errors() {
        // an identity provider isn't protectable/packable
        let r = generate(&req(Operation::Pack, &["ontos-idp-okta"], false));
        assert!(matches!(r, Err(GenError::NotApplicable { .. })), "got {r:?}");
    }

    #[test]
    fn emits_wfen_yaml() {
        let wf = generate(&req(Operation::Backup, &["ontos-stor-netapp-ontap"], true)).unwrap();
        let yaml = to_wfen_yaml(&wf);
        assert!(yaml.contains("wfkind: dag"));
        assert!(yaml.contains("command: aoex pkmg pack --mode delta --source netapp-ontap"));
    }

    #[test]
    fn generate_then_schedule_through_workload_planner() {
        use wfen_lib_planner::{Node, Objective};
        let r = req(Operation::Pack, &["ontos-stor-netapp-ontap", "ontos-stor-qumulo"], false);
        // wide node: both pack tasks (cpu/io 1.0 each) run concurrently
        let wide = vec![Node::new("n1", [("cpu", 2.0), ("io", 2.0)])];
        let (_wf, s) = generate_and_schedule(&r, &wide, Objective::Makespan).unwrap();
        assert_eq!(s.placements.len(), 2);
        assert_eq!(s.makespan, 100);
        // narrow node: cpu 1.0 cannot hold 1.0+1.0 -> the planner serializes them
        let narrow = vec![Node::new("n1", [("cpu", 1.0), ("io", 2.0)])];
        let (_wf, s2) = generate_and_schedule(&r, &narrow, Objective::Makespan).unwrap();
        assert_eq!(s2.makespan, 200);
    }
}
