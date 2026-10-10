//! # product-memcached
//!
//! Vendor: open-source community (originated at LiveJournal
//! 2003; widely deployed since). The pure-cache cousin of
//! Redis — RAM-only, no persistence, no data structures
//! beyond opaque key→value, no replication. Wins on
//! simplicity + raw RAM throughput; loses on durability +
//! features.
//!
//! Notable Memcached vocabulary:
//!   - **Single instance** is the unit; sharding /
//!     clustering happens **client-side** (consistent
//!     hashing across multiple instance endpoints —
//!     ketama is the de-facto standard).
//!   - **Slabs + chunks** — internal allocation strategy
//!     to avoid fragmentation; configurable via
//!     `-f <factor>` startup flag.
//!   - **LRU eviction** — when an instance fills, oldest
//!     entries are reaped; backup tools must accept that
//!     a live cache can't be enumerated point-in-time
//!     without freezing.
//!   - **Binary protocol** vs **ASCII (text) protocol** —
//!     both are wire surfaces; binary is more efficient,
//!     ASCII more debuggable.
//!
//! Backup model:
//!   - **There is no canonical backup.** Memcached is
//!     designed to be ephemeral — it's a cache, not a
//!     store. Backup tooling that targets it is rare.
//!   - **Stats / config** — `stats settings` + `stats slabs`
//!     give the live runtime config; `stats items` +
//!     `stats cachedump <slab> <count>` (binary protocol +
//!     `cachedump` is debug-only and rate-limited) can
//!     enumerate keys for migration purposes.
//!   - **Custom dump** — operators wanting a rough capture
//!     iterate `lru_crawler metadump all` (since 1.4.31)
//!     for keys, then GET each.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    /// ASCII text protocol — debug-friendly, slightly less
    /// efficient.
    #[default]
    Ascii,
    /// Binary protocol — more efficient, less inspectable
    /// on the wire.
    Binary,
    /// Meta protocol — newer (1.6.x+) text-based protocol
    /// with structured commands.
    Meta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth — single-tenant network only.
    None,
    /// SASL — only the binary protocol supports it.
    /// `mechanism` is typically `PLAIN`.
    Sasl {
        username: String,
        password_env: String,
        mechanism: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Comma-separated `host:port` list. Sharding is
    /// client-side; multiple endpoints form the consistent-
    /// hash ring.
    pub endpoints: String,
    pub protocol: Protocol,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("memcached client error: {0}")]
    Client(String),
    #[error("SASL auth handshake failed: {0}")]
    Auth(String),
    #[error("endpoint `{endpoint}` unreachable")]
    EndpointUnreachable { endpoint: String },
    #[error("SASL not supported under ASCII protocol")]
    SaslRequiresBinary,
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-memcached",
    category: "cache",
    vendor: "memcached",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
