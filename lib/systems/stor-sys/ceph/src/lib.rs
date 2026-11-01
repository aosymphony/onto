//! # product-ceph
//!
//! Vendor: Ceph Fndn / Red Hat / IBM. Product-fndn
//! crate covering the Ceph distributed storage product across all
//! three access subsystems:
//!
//! | Subsystem | Discoverer crate                   | Purpose                  |
//! |-----------|------------------------------------|--------------------------|
//! | Cluster   | `disc-intn-fs-ceph-cluster`    | Topology, mons, OSDs     |
//! | RADOS     | `disc-intn-fs-ceph-rados`      | Object pools             |
//! | RBD       | `disc-intn-fs-ceph-rbd`        | Block-device images      |
//! | RGW       | `disc-intn-fs-ceph-rgw`        | S3-compatible gateway    |
//!
//! All four sub-discoverers share [`AccessPattern`] and [`Config`];
//! cluster topology types ([`Topology`], [`MonMap`], [`OsdMap`],
//! [`Pool`], [`MdsMap`], [`FsInfo`], [`PoolType`]) live here too
//! since the per-subsystem crates all reference them.
//!
//! ## Three access patterns
//!
//! Ceph clusters can be queried via three different mechanisms,
//! each with operational tradeoffs:
//!
//! * **CLI** (default) — shells out to `ceph` admin tools. Stable
//!   output across releases, requires CLI on the host.
//! * **REST** — Ceph manager dashboard REST API. Network-only, no
//!   CLI dependency, requires manager dashboard enabled.
//! * **librados** — direct C-library FFI. Lowest overhead, requires
//!   Ceph dev headers at build time.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

// ─── Config + access pattern ─────────────────────────────────────

/// Choice of access pattern for talking to the Ceph cluster /
/// subsystem. Same enum is consumed by all 4 sub-discoverers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AccessPattern {
    /// Shell out to `ceph` CLI tools — recommended default.
    #[default]
    Cli,
    /// Use the Ceph manager dashboard REST API.
    Rest { base_url: String },
    /// Use librados FFI bindings — requires Ceph dev libs at build time.
    Librados { conf_path: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Which mechanism to use to talk to Ceph.
    #[serde(default)]
    pub access: AccessPattern,
}

// ─── Cluster topology vocabulary ─────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Topology {
    pub fsid: String,
    pub cluster_name: String,
    pub ceph_version: String,
    pub mon_map: MonMap,
    pub osd_map: OsdMap,
    pub pool_list: Vec<Pool>,
    pub mds_map: MdsMap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MonMap {
    pub epoch: u32,
    pub mons: Vec<Mon>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mon {
    pub rank: u32,
    pub name: String,
    pub addr: String,
    pub public_addrs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct OsdMap {
    pub epoch: u32,
    pub osd_count: u32,
    pub osd_up: u32,
    pub osd_in: u32,
    pub osds: Vec<Osd>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Osd {
    pub id: u32,
    pub uuid: String,
    pub up: bool,
    pub in_cluster: bool,
    pub host: String,
    pub weight: f32,
    pub crush_class: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pool {
    pub id: u32,
    pub name: String,
    pub pool_type: PoolType,
    pub size: u32,
    pub min_size: u32,
    pub pg_num: u32,
    pub pgp_num: u32,
    pub crush_rule: u32,
    pub erasure_profile: Option<String>,
    pub used_bytes: u64,
    pub max_avail_bytes: u64,
    pub object_count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PoolType {
    Replicated,
    Erasure,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MdsMap {
    pub epoch: u32,
    pub fs_count: u32,
    pub filesystems: Vec<FsInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FsInfo {
    pub name: String,
    pub metadata_pool_id: u32,
    pub data_pool_ids: Vec<u32>,
    pub max_mds: u32,
    pub active_mds_count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_pattern_default_is_cli() {
        assert_eq!(AccessPattern::default(), AccessPattern::Cli);
    }

    #[test]
    fn config_default_is_cli_access() {
        let c = Config::default();
        assert_eq!(c.access, AccessPattern::Cli);
    }

    #[test]
    fn topology_default_construction() {
        let t = Topology::default();
        assert_eq!(t.fsid, "");
        assert_eq!(t.osd_map.osd_count, 0);
        assert_eq!(t.pool_list.len(), 0);
    }

    #[test]
    fn pool_type_serialization() {
        let t = PoolType::Replicated;
        let s = serde_json::to_string(&t).unwrap();
        assert_eq!(s, "\"replicated\"");
    }

    #[test]
    fn access_pattern_round_trips() {
        let cases = [
            AccessPattern::Cli,
            AccessPattern::Rest { base_url: "https://mgr:8443".into() },
            AccessPattern::Librados { conf_path: "/etc/ceph/ceph.conf".into() },
        ];
        for c in cases {
            let j = serde_json::to_string(&c).unwrap();
            let back: AccessPattern = serde_json::from_str(&j).unwrap();
            assert_eq!(back, c);
        }
    }
}

/// Storage-product characteristics — see
/// [`iasf_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[iasf_entity::StorAttribute] = &[
    iasf_entity::StorAttribute::Block,
    iasf_entity::StorAttribute::File,
    iasf_entity::StorAttribute::Object,
    iasf_entity::StorAttribute::Multiprotocol,
    iasf_entity::StorAttribute::Distributed,
    iasf_entity::StorAttribute::SoftwareDefined,
    iasf_entity::StorAttribute::Enterprise,
    iasf_entity::StorAttribute::Hpc,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-ceph",
    category: "stor",
    vendor: "ceph",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Volume), iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem), iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Snapshot, iasf_entity::KnownAction::SnapDiff, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn, iasf_entity::RelationshipKind::ConnectedTo],
}}
