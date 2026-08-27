# ao-onto — library workspace (no CLI/deploy). See ../ao/LAYOUT-conventions.md.
.PHONY: help build tests unit-tests integration-tests docs-tests \
mutation-tests cli-tests catalog gui-tests doc man fmt clippy examples docs

help:              ## list the targets
	@grep -hE '^[a-z][a-z0-9-]*:.*##' $(MAKEFILE_LIST) \
	  | sed -e 's/:[^#]*##/	/' | sort | expand -t 20

build:    ## cargo build the workspace
	cargo build --workspace

tests:             ## the five TEST suites; catalog + mutants are opt-in
	bash scripts/aoctl.sh onto test --skip mutation --skip catalog

unit-tests:        ## the #[cfg(test)] modules inside the crates
	bash scripts/aoctl.sh onto test unit

integration-tests: ## tests/*.rs — each its own crate, public API only
	bash scripts/aoctl.sh onto test integration

doc-tests:         ## the examples in the doc comments
	bash scripts/aoctl.sh onto test doc

mutation-tests:    ## does a test actually ASSERT? (cargo-mutants; slow)
	bash scripts/aoctl.sh onto test mutation

cli-tests:         ## the shell scenario suite (specs/test/cli/scenarios.tab)
	bash scripts/aoctl.sh onto test cli

catalog:           ## what is testable here, and what tests it
	bash scripts/aoctl.sh onto test catalog

gui-tests:         ## the GUI suite (gui/<app> workspaces)
	bash scripts/aoctl.sh onto test gui

docs:      ## build the API docs into target/doc
	bash scripts/aoctl.sh onto generate docs

man:               ## regenerate committed man pages from the clap tree
	bash scripts/aoctl.sh onto generate man

fmt:
	cargo fmt --all

clippy:
	cargo clippy --workspace --all-targets

examples:          ## run the shipped examples as smoke tests
	bash scripts/aoctl.sh onto example
