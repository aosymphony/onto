---
kind: architecture
---

**ONTO — The vocabulary of external products**

*One typed description per external product: how AO addresses it, how it authenticates, what it can do, which versions it is written for, what identifies one instance, and where it stands in the standards*

aomation GmbH, Hamburg — December 2026

# 1. What onto is

- onto is a library family: it ships types, no command, no daemon.
- One crate per external product — an *ontos* — exposes a `Config` (how to address the product), an `Auth` (usually fndn's `HttpServiceAuth`) and a product `Error`.
- 343 ontos are registered: 8 in the open part (`op/onto`: Docker, MySQL, PostgreSQL, btrfs, ext4, XFS, ZFS, S3), 335 in the closed part (`cl/onto`).
- The closed part also holds `onto-registry` (links every ontos) and `onto-generator` (compiles a goal into a workflow from the declared capabilities).
- The crates live under `lib/systems/<category>/<product>` and, for the product groups, `lib/products/<group>/<product>` (mftr, obsv, prot).
- Consumers are the families that speak to external systems: disc, extr, emit, prot, mftr, trfm.

# 2. The registry

- Every ontos registers one `OntosType` with `onto_core::register_ontos!`: `id`, `category`, `vendor`, `object_kinds`, `capabilities`, `actions`, `links`.
- The registry is collected at link time (`inventory`): `onto_core::all()` returns every ontos linked into the program.
- `onto_core::get(id)` reads one ontos, `by_capability` and `by_action` filter.
- An action is only declared with the capability that gates it (`KnownAction::required_capability`); a test of the registry holds this for all ontos.
- The categories: bpms, cache, cloud, cm, ctr, db, erp, fabric, fc, fs, iac, idp, ipaas, mftr, msg, net, objstor, obsv, orc, prot, rpa, saas, stor, stor-net, vm, wf, wl.
- An id is `ontos-<category>-<product>`; eleven ids carry an older first segment (`ontos-virt-…` in category `vm`, `ontos-stor-brocade-san` and `ontos-stor-cisco-mds` in `stor-net`).

# 3. Versions, stability, identity

- An ontos describes itself beyond its capabilities with `onto_core::register_ontos_meta!` (`OntosMeta`).
- `versions`: the ranges of product versions the vocabulary is written for, inclusive at both ends, an open end allowed.
- `onto_core::version_supported(id, version)` answers yes, no, or unknown (no range declared).
- `stability`: `experimental` (may change, no recorded run against the product), `stable` (changes only additively), `deprecated` (kept one release more, names its successor).
- An ontos without a declaration is `experimental`.
- `identity`: the attributes that identify one instance of the product, for de-duplication by discovery and the asset register.
- `onto_core::identity_keys(id)` returns the declared keys, else the default of the category (`host`, `port`, `database` for a database; `vendor`, `serial_number` for an array; `endpoint`, `bucket` for object storage).
- The eight open ontos declare versions, stability and identity keys; the closed ontos use the defaults until their recorded runs name the versions.

# 4. Secrets

- A `Config` or `Auth` never prints a secret: `Debug` shows `<redacted>` for a password, token, key, client secret, assertion and for the password inside a connection string or URL.
- A secret field may hold a reference instead of the value: `env:NAME`, `file:/abs/path` (mode 0600), `vault:<connection>/<path>#<field>` (a field of a secret in OpenBao), `safe://<backend>/<path>#<field>`, `credential:<name>`.
- A reference is no secret and stays readable.
- `HttpServiceAuth::resolve_refs` swaps the references for the values right before the call; `ifas_entity::FleetResolver` is the fleet's resolution path (`vault:` and `safe://` through safe's resolver, with AO's policy and audit line).
- `HttpServiceAuth::inline_secrets` names the fields that still hold a value inline.
- A connection string names its password by reference: `postgres://ao@db1/ao?password_ref=vault:bao/ao/pg%23password`.
- `onto_core::DsnConfig` is implemented by every `Config` with a `dsn`: `dsn_without_password` (what a client may get on its command line), `resolve_password` (the password to hand over out of band), `dsn_shown` (the form for a log), `secret_findings` (an inline password, another inline secret parameter, a reference that does not parse).
- A password written inline still works and is reported by `secret_findings`.

# 5. The ontology export

- `onto_core::owl::to_turtle()` writes the vocabulary as OWL 2 in Turtle from the registry: systems and product groups alike.
- A class per category under `onto:Ontos`, a class per ontos under its category.
- Capabilities, actions, relation kinds and asset kinds are individuals; an ontos class carries them as `owl:hasValue` restrictions on `onto:hasCapability`, `onto:supportsAction`, `onto:linksBy`, `onto:manifestsAs`.
- An action names the capability that gates it (`onto:requiresCapability`).
- Vendor, stability, supported versions, identity keys and the crosswalk are annotations.
- The published file is `cl/onto/specs/ontology/onto.ttl`; a test of `onto-registry` fails when the file and the code differ (`AO_ONTOLOGY_WRITE=1` rewrites it).
- The namespace is `https://aomation.net/ontology/onto#`.

# 6. The crosswalk to the standards

- `onto_core::crosswalk(id)` answers where an ontos stands in OpenTelemetry, DMTF CIM and CSDM.
- OpenTelemetry: the value of `db.system.name` for databases and caches (`postgresql`, `mysql`, `mariadb`, `microsoft.sql_server`, `oracle.db`, `ibm.db2`, `mongodb`, `sap.hana`, `redis`, …), of `messaging.system` for brokers (`kafka`, `rabbitmq`, `aws_sqs`, `servicebus`, …), of `cloud.provider` for clouds.
- `onto_core::crosswalk::by_otel(attribute, value)` finds the ontos a telemetry signal names.
- CIM: the class per category (`CIM_DatabaseSystem`, `CIM_FileSystem`, `CIM_ComputerSystem` for arrays, hypervisors and switches, `CIM_AdminDomain` for a fabric, `CIM_ApplicationSystem` for software products).
- CSDM: the ServiceNow CMDB class per category, with the product class where one exists (`cmdb_ci_db_postgresql_instance`, `cmdb_ci_storage_server`, `cmdb_ci_kubernetes_cluster`, `cmdb_ci_appl`).
- No name is a guess: where a standard has no fitting class the answer is none (object storage and containers in CIM, Podman in CSDM).
- The class names follow the published standards; a spot-check against their current releases is due before external use.

# 7. Attribute templates

- `templates/<class>/<system>.yaml` declares the config and status attributes of a kind, with type and per-attribute targetability and actuation.
- Two templates exist: `db/postgres.yaml`, `vm/vsphere.yaml`.
- They are consumed through fndn's `ifas_estate::AssetTemplate` (`instantiate`, `check_given`).

# 8. Checking a configuration

- Every ontos registers its `Config` with the parser that reads it (`onto_core::register_config!`).
- `onto_core::check_config(id, json)` answers whether a given JSON document is a configuration of that ontos; `check_config_text` takes the text.
- The ontos's own parser decides: a missing field, a wrong type or an unknown variant is refused in the parser's words, with the ontos id in front.
- A caller checks a configuration without linking the ontos's type: the id is enough.
- `onto_core::config_checks()` lists the registered checks; 340 of the 343 ontos carry a `Config` (Satellite, orcharhino and S3 object storage have none of their own).
- A published JSON Schema of the configurations is not there yet: it rests on the JSON Schema of fndn's asset model (the auth and runner types every `Config` uses).

# 9. Tests

- `cargo test --workspace` in `op/onto` and in `cl/onto`.
- onto-core: the registry wiring, the capability gate of every action, versions and ranges, identity keys of every category, the DSN rules, the Turtle export, the crosswalk, the configuration check.
- onto-registry: the whole vocabulary is collected, the published ontology is whole and current, the crosswalk covers the vocabulary, ids are unique and well formed, every `Config` is registered for the check.
- Product crates: default pins, and for the ontos with a secret a test that `Debug` prints none.
