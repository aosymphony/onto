---
translated_from: {source: ../README.md, sha256: ec7c4a989a4dacad31e2573507de73ef2fa49deea438122a0b398c3e35b64fb2, lang: de}
---

# onto — Config/Auth/Error-Vokabular je externem Produkt

**Liefert das typisierte Vokabular `Config` / `Auth` / `Error` für jedes
externe Produkt, das die AO-Plattform anbindet.** Eine kleine
`product-fndn`-Crate je Hersteller/Produkt (343 Crates unter
`lib/systems/<cat>/<id>/` und `lib/products/<group>/<id>/`, 8 davon in
diesem offenen Teil) stellt eine serde-`Config` bereit, die beschreibt, wie
dieses Produkt angesprochen wird, einen `Auth`-Typ (meist das kanonische
`HttpServiceAuth` von fndn) und einen produktspezifischen `Error`. Diese
Crates sind **nur Vokabular** — die Discoverer, Extraktoren und
Emitter, die sie nutzen, liegen in `disc` / `extr` / `emit` /
`obsv`. Aus `base` herausgelöst (es machte ~86 % dieses Repos aus, ein
anderes Anliegen als herstellerunabhängige kanonische Typen), damit die
fndn-Grundebene schlank bleibt.

> **Substrat · eingebettet** · Oberflächen: **Bibliothek**

## Oberflächen

- **Bibliothek** — hängen Sie von den Crates `ontos-<cat>-<id>` ab (zum Beispiel
  `ontos-db-pg`, `ontos-db-mysql`). Jede liefert `Config`
  + `Auth` + `Error` für ein externes Produkt und sonst nichts; ein
  Emitter/Extraktor zieht genau die Produkte herein, mit denen er spricht. Kein CLI,
  keine GUI, keine Binaries — dieses Repo liefert Typen, keine Kommandos.

## Aufbau

```
onto/
├── lib/core/             onto-core: the registry (OntosType), versions,
│                         stability and identity keys (OntosMeta), the DSN
│                         rules, the OWL export, the crosswalk
├── lib/systems/<cat>/<id>/  one product-fndn crate per external product,
│                         e.g. lib/systems/db/pg — each exposes Config +
│                         Auth (fndn's HttpServiceAuth) + Error
├── templates/            attribute templates per kind
├── docs/md/              vocabulary.md — the family document
├── scripts/              aoex.sh — build, test, generate
├── Makefile              build / test / doc / fmt / clippy
└── Cargo.toml            workspace
```

Der Aufbau folgt [`../ao/LAYOUT-conventions.md`](../ao/LAYOUT-conventions.md)
(eine Bibliothek: kein `cli/`, kein `deploy/`, keine Man-Pages).

Die 343 Crates sind in Produktkategorien gruppiert (der geschlossene Teil `cl/onto` enthält 335 davon, das Register und den Generator):

| Kat. | Was | Kat. | Was |
|---|---|---|---|
| `fs` | Dateisysteme / NAS-Clients und -Server | `db` | Datenbanken |
| `wf` | Workflow / CI-CD / Scheduler | `stor` | Speicher-Arrays |
| `prot` | Cyber-Protect- / Backup-Produkte | `objstor` | Objektspeicher |
| `msg` | Messaging / Streaming | `bpms` | BPM-Suiten |
| `rpa` | RPA-Plattformen | `orc` | Orchestratoren |
| `mftr` | Managed File Transfer | `cache` | Caches |
| `wl` | Workload-Manager / Scheduler | `net` | Netzwerkgeräte |
| `idp` | Identity-Provider | `cloud` | Cloud-Konten |
| `fabric` | Interconnect-Fabrics | `vm` | Hypervisoren |
| `saas` | SaaS-Apps | `ipaas` | Integration-PaaS |
| `obsv` | Observability | `iac` | Infrastructure as Code |
| `cm` | Konfigurationsmanagement | `stor-net` | Speichernetze |

Jede Crate ist ein Blatt: Sie hängt nur von `fndn-asset-entity` (aus `fndn`)
plus `serde` / `thiserror` ab.

## Secrets

- Eine `Config` oder ein `Auth` gibt nie ein Secret aus: `Debug` zeigt `<redacted>` für ein Passwort, Token, einen Schlüssel, ein Client-Secret, eine Assertion und für das Passwort in einer Verbindungszeichenkette oder URL (`ifas_entity::redacted_debug!`, das eigene `Debug` von `HttpServiceAuth`).
- Ein Secret-Feld darf statt des Werts eine Referenz enthalten — in der Schreibweise der Flotte: `env:NAME`, `file:/abs/path` (Modus 0600), `vault:<connection>/<path>#<field>` (ein Feld eines Secrets in OpenBao), `safe://<backend>/<path>#<field>`, `credential:<name>`. Eine Referenz ist kein Secret und bleibt in `Debug` lesbar.
- `HttpServiceAuth::resolve_refs` tauscht die Referenzen unmittelbar vor dem Aufruf gegen die Werte; `ifas_entity::FleetResolver` ist der Auflösungsweg der Flotte (`vault:` und `safe://` über den Resolver von safe, mit Richtlinie und Audit-Zeile von AO).
- `HttpServiceAuth::inline_secrets` nennt die Felder, die noch einen Wert direkt enthalten.
- Eine Verbindungszeichenkette nennt ihr Passwort per Referenz: `postgres://ao@db1/ao?password_ref=vault:bao/ao/pg%23password` (`#` geschrieben als `%23`).
- `onto_core::DsnConfig` (implementiert von jeder `Config` mit einem `dsn`): `dsn_without_password` ist, was ein Client auf seiner Kommandozeile bekommen darf, `resolve_password` das Passwort zur getrennten Übergabe (`PGPASSWORD`, `MYSQL_PWD`, eine Optionsdatei mit 0600), `dsn_shown` die Form für ein Log, `secret_findings` was eine Konfigurationsprüfung meldet (ein direkt eingetragenes Passwort, ein anderer direkt eingetragener geheimer Parameter, eine nicht lesbare Referenz).
- Ein direkt eingetragenes Passwort (`user:pass@`, `password=`) funktioniert weiterhin und wird von `secret_findings` gemeldet.

## Versionen, Stabilität, Identität, Ontologie, Zuordnung

- `onto_core::register_ontos_meta!` deklariert die unterstützten Produktversionen, die Stabilitätsstufe (experimental, stable, deprecated) und die Identitätsschlüssel eines Ontos; `version_supported`, `stability`, `identity_keys` lesen sie.
- `onto_core::owl::to_turtle()` schreibt das Vokabular als OWL 2 in Turtle (Fähigkeiten, Aktionen und Beziehungen als Eigenschaften).
- `onto_core::crosswalk(id)` nennt den OpenTelemetry-Wert, die CIM-Klasse und die CSDM-Klasse eines Ontos.
- Das Dokument der Familie: [`docs/md/vocabulary.md`](docs/md/vocabulary.md).

## Abhängigkeiten / Abhängige

Dieses Repo (ein Bibliotheks-Repo — kein Familien-CLI) steht in den zwei
Abhängigkeitsgraphen der Flotte nur über den Rust-Graphen. Kantenkonvention: Eine Kante
zeigt von der Abhängigkeit → zum Abhängigen, Abhängigkeiten sind also eingehende Nachbarn und
Abhängige ausgehende Nachbarn.

**Der Rust-Graph** — Repos (Familien), die die Crates der anderen per
Git-Tag importieren:

- **rust-dependencies:** `fndn` — die Crate `fndn-asset-entity`, für die
  gemeinsamen Primitive `HttpServiceAuth` / `RunnerKind`, die die Typen je Produkt
  wiederverwenden. Der geschlossene Teil fügt `wfen` hinzu (`wfen-lib-planner`, genutzt von der
  Generator-Crate). Sonst nichts über Repo-Grenzen.
- **rust-dependents:** nachgelagerte Repos (Familien), die
  gegen externe Systeme finden/extrahieren/ausgeben — `disc`,
  `emit`, `extr`, `obsv` —, jedes
  mit den wenigen `ontos-*`-Crates für die Produkte, die es
  anbindet.

Nicht Teil des Workflow-Graphen — ein Bibliotheks-Repo ist nur über den
Rust-Graphen eingebunden.

## Bauen / testen

```sh
cargo build --workspace
cargo test  --workspace
```

## Einbindung ins Polyrepo

WIE der Rust-Graph oben technisch verdrahtet ist: Jede Kante über Repo-Grenzen
ist per Git-Tag gegen `github.com/aosymphony/*` festgelegt, sodass ein frischer
eigenständiger Klon baut, indem er
seine Geschwister von GitHub holt. Für die lokale gemeinsame Entwicklung lenkt ein von Git ignorierter
Override `[patch]` in `.cargo/config.toml` (erzeugt von
`ao/scripts/build/cohort-convert-to-patch.py`) diese Abhängigkeiten auf die daneben liegenden
Arbeits-Checkouts um. Jedes Repo bauen/testen Sie mit `ao/fleet/build-all.sh`.

Jede Crate erbt `version` / `edition` / `rust-version` / `license` /
`authors` aus `[workspace.package]` in der `Cargo.toml` der Wurzel; Paketnamen
werden aus dem Pfad abgeleitet (Pfad relativ zu `systems` mit `/`→`-`).

## Diagramme

- Jedes Bild unten erzeugt `aoex diag` aus einer Quelle, die AO hält — nie von Hand gezeichnet; `aoex diag export --docs` auf dieser Seite zeichnet sie neu, und die Gate-Prüfung check-doc-diagrams der Flotte schlägt bei einem veralteten Bild fehl.
- Die Begriffe: Ein DAG (gerichteter azyklischer Graph) hat Pfeile in eine Richtung und keinen Pfad, der zurückführt — eine Karte, eine Build-Reihenfolge, eine Kette; ein DG (gerichteter Graph) darf einen haben — die Abhängigkeiten der Familien, ein Netzwerk, ein Zustandsautomat.

- Als UML-Komponente: was sie nutzt, wer sie nutzt, die Daemons, die sie mitbringt.

<!-- diag:view uml_component_onto -->
![UML: onto — Komponenten](docs/diagrams/types/uml_component_onto.svg)

- Die Produkte, mit denen AO spricht, als OWL-Klassenhierarchie (Ontologie).

<!-- diag:view ontology_onto_taxonomy -->
![Ontologie: die Produkte, mit denen AO spricht — Klassen](docs/diagrams/types/ontology_onto_taxonomy.svg)
