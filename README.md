# ao-onto — per-external-product Config/Auth/Error vocabulary

**Supplies the typed `Config` / `Auth` / `Error` vocabulary for every
external product the AO platform integrates with.** One small
`product-fndn` crate per vendor/product (343 crates under
`lib/systems/<cat>/<id>/` and `lib/products/<group>/<id>/`, 8 of them in
this open part) exposes a serde `Config` describing how to address
that product, an `Auth` type (commonly the canonical
`asset::HttpServiceAuth` alias), and a product-specific `Error`. These
crates are **vocabulary only** — the discoverers, extractors, and
emitters that consume them live in `ao-disc` / `ao-extr` / `ao-emit` /
`ao-mftr` / `ao-prot`. Split out of `ao-base` (it was ~86% of that repo, a
distinct concern from vendor-independent canonical types) so the
fndn floor stays lean.

> **substrate · embedded** · surfaces: **library**

## Surfaces

- **Library** — depend on the `ontos-<cat>-<id>` crates (e.g.
  `ontos-db-ora`, `ontos-wf-cicd-gitlab`). Each provides `Config`
  + `Auth` + `Error` for one external product and nothing else; an
  emitter/extractor pulls in exactly the products it speaks to. No CLI,
  no GUI, no binaries — this repo ships types, not commands.

## Layout

```
ao-onto/
├── lib/core/             onto-core: the registry (OntosType), versions,
│                         stability and identity keys (OntosMeta), the DSN
│                         rules, the OWL export, the crosswalk
├── lib/systems/<cat>/<id>/  one product-fndn crate per external product,
│                         e.g. lib/systems/db/pg — each exposes Config +
│                         Auth (asset::HttpServiceAuth) + Error
├── templates/            attribute templates per kind
├── docs/md/              vocabulary.md — the family document
├── scripts/              deploy.sh generate — man pages, cli.yaml, API docs
├── Makefile              build / test / doc / fmt / clippy
└── Cargo.toml            workspace
```

Layout follows [`../ao/LAYOUT-conventions.md`](../ao/LAYOUT-conventions.md)
(a Library: no `cli/`, `deploy/`, or man pages).

The 343 crates are grouped into product categories (the closed part `cl/onto` holds 335 of them, the registry and the generator):

| Cat | What | Cat | What |
|---|---|---|---|
| `fs` | filesystems / NAS clients & servers | `db` | databases |
| `wf` | workflow / CI-CD / schedulers | `stor` | storage arrays |
| `prot` | cyber-protect / backup products | `objstor` | object storage |
| `msg` | messaging / streaming | `bpms` | BPM suites |
| `rpa` | RPA platforms | `orc` | orchestrators |
| `mftr` | managed file transfer | `cache` | caches |
| `wl` | workload managers / schedulers | `net` | network gear |
| `idp` | identity providers | `cloud` | cloud accounts |
| `fabric` | interconnect fabrics | `vm` | hypervisors |
| `saas` | SaaS apps | `ipaas` | integration PaaS |
| `obsv` | observability | `iac` | infra-as-code |
| `cm` | config management | `stor-net` | storage networking |

Each crate is a leaf: it depends only on `fndn-asset-entity` (from `ao-fndn`)
plus `serde` / `thiserror`.

## Secrets

- A `Config` or `Auth` never prints a secret: `Debug` shows `<redacted>` for a password, token, key, client secret, assertion and for the password inside a connection string or URL (`ifas_entity::redacted_debug!`, `HttpServiceAuth`'s own `Debug`).
- A secret field may hold a reference instead of the value — the fleet's grammar: `env:NAME`, `file:/abs/path` (mode 0600), `vault:<connection>/<path>#<field>` (a field of a secret in OpenBao), `safe://<backend>/<path>#<field>`, `credential:<name>`. A reference is no secret and stays readable in `Debug`.
- `HttpServiceAuth::resolve_refs` swaps the references for the values right before the call; `ifas_entity::FleetResolver` is the fleet's resolution path (`vault:` and `safe://` through safe's resolver, with AO's policy and audit line).
- `HttpServiceAuth::inline_secrets` names the fields that still hold a value inline.
- A connection string names its password by reference: `postgres://ao@db1/ao?password_ref=vault:bao/ao/pg%23password` (`#` written `%23`).
- `onto_core::DsnConfig` (implemented by every `Config` with a `dsn`): `dsn_without_password` is what a client may get on its command line, `resolve_password` the password to hand over out of band (`PGPASSWORD`, `MYSQL_PWD`, a 0600 option file), `dsn_shown` the form for a log, `secret_findings` what a configuration check reports (an inline password, another inline secret parameter, a reference that does not parse).
- A password written inline (`user:pass@`, `password=`) still works and is reported by `secret_findings`.

## Versions, stability, identity, ontology, crosswalk

- `onto_core::register_ontos_meta!` declares the supported product versions, the stability level (experimental, stable, deprecated) and the identity keys of an ontos; `version_supported`, `stability`, `identity_keys` read them.
- `onto_core::owl::to_turtle()` writes the vocabulary as OWL 2 in Turtle (capabilities, actions and relations as properties).
- `onto_core::crosswalk(id)` names the OpenTelemetry value, the CIM class and the CSDM class of an ontos.
- The family document: [`docs/md/vocabulary.md`](docs/md/vocabulary.md).

## Dependencies / Dependents

This repo (a library repo — no family CLI) sits in the fleet's two
dependency graphs through the Rust one only. Edge convention: an edge
points dependency → dependent, so dependencies are in-neighbours and
dependents out-neighbours.

**The Rust graph** — repos (families) importing each other's crates by
git tag:

- **rust-dependencies:** `ao-asfm` — the `fndn-asset-entity` crate, for the
  shared `HttpServiceAuth` / `RunnerKind` primitives the per-product
  types reuse — and `ao-wfen` (`wfen-lib-planner`, consumed by the
  generator crate). Nothing else cross-repo.
- **rust-dependents:** downstream repos (families) that
  discover/extract/emit against external systems — `ao-disc`,
  `ao-emit`, `ao-extr` — each
  consuming the handful of `ontos-*` crates for the products it
  integrates with.

Not part of the workflow graph — a library repo integrates through the
Rust graph only.

## Build / test

```sh
cargo build --workspace
cargo test  --workspace
```

## Polyrepo integration

HOW the Rust graph above is wired mechanically: every cross-repo edge
is pinned by git tag against `github.com/bs2910/ao-*`, so a fresh
standalone clone builds by
fetching its siblings from GitHub. For local co-development a gitignored
`.cargo/config.toml` `[patch]` override (generated by
`ao/scripts/build/cohort-convert-to-patch.py`) redirects those deps at the working sibling
checkouts. Build/test every repo with `ao/fleet/build-all.sh`.

Every crate inherits `version` / `edition` / `rust-version` / `license` /
`authors` from `[workspace.package]` in the root `Cargo.toml`; package
names are path-derived (`systems`-relative path with `/`→`-`).

## Diagrams

- Every picture below is generated by `aoex diag` from a source AO holds — never drawn by hand; `aoex diag export --docs` on this page redraws them, and the fleet gate check-doc-diagrams fails on a stale one.
- The terms: a DAG (directed acyclic graph) has arrows one way and no path that comes back — a card, a build order, a chain; a DG (directed graph) may have one — the families' needs, a network, a state machine.

- As a UML component: what it uses, what uses it, the daemons it ships.

<!-- diag:view uml_component_onto -->
![UML: onto — components](docs/diagrams/types/uml_component_onto.svg)

- The products AO speaks to as an OWL class hierarchy (ontology).

<!-- diag:view ontology_onto_taxonomy -->
![Ontology: the products AO speaks to — classes](docs/diagrams/types/ontology_onto_taxonomy.svg)
