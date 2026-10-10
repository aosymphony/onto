# Asset templates

Per-kind asset (config/status) TEMPLATES (user-ruled 2026-08-15):
the schema each taxonomy coordinate instantiates when discovery finds
a real system — declared config + status attributes with type and
per-attribute targetability/actuation. One yaml per system,
`templates/<class>/<system>.yaml`, kind = the onto coordinate.
Consumed via `asif_estate::AssetTemplate` (instantiate / check_given).
Instances live in the register (current), the obsv lake (history) and
git-versioned config/estates (given targets) — templates live HERE,
beside the taxonomy they model.
