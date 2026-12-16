# Everyday commands for Temgi. Run `make` (or `make help`) to list them.
# Needs: Docker (compose v2), Rust 1.94+ (rustup), Bun 1.4+, jq for `make seed`, Node 22 for `make e2e`.

SHELL := /bin/bash
.DEFAULT_GOAL := help

# `cargo run` does not read .env itself, so make loads it and exports its variables.
-include .env
export $(shell sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*/\1/p' .env 2>/dev/null)
# Older .env files had WEB_DIR=web, which serves the unbuilt sources; the build lives in web/dist.
ifeq ($(WEB_DIR),web)
WEB_DIR := web/dist
endif

COMPOSE ?= docker compose
BUN     ?= bun
CARGO   ?= cargo
USER_NAME ?= ala
# Oldest rustc that builds Temgi: the rust-version in Cargo.toml.
RUST_MIN := $(shell sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)

.PHONY: help env rust setup up stack down logs reset web watch run dev seed token \
        test e2e-install e2e fmt lint check clean

help: ## List the targets
	@awk 'BEGIN {FS = ":.*## "} /^## --- / {printf "\n%s\n", substr($$0, 8, index(substr($$0, 8), " ") - 1)} /^[a-zA-Z0-9_-]+:.*## / {printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

## --- Setup ---------------------------------------------------------------

env: ## Create .env from .env.example (keeps an existing .env)
	@test -f .env || { cp .env.example .env && echo "Created .env from .env.example"; }

rust: ## Check that rustc is at least Cargo.toml's rust-version
	@have=$$(rustc --version 2>/dev/null | awk '{print $$2}'); \
	if [ -z "$$have" ]; then echo "rustc not found: install Rust from https://rustup.rs" >&2; exit 1; fi; \
	if ! awk -v have="$$have" -v need="$(RUST_MIN)" 'BEGIN { split(have, h, "[.-]"); split(need, n, "."); \
	    for (i = 1; i <= 3; i++) { if (h[i] + 0 != n[i] + 0) exit !(h[i] + 0 > n[i] + 0) } }'; then \
	  echo "rustc $$have is too old: Temgi needs $(RUST_MIN) or newer. Run: rustup update stable" >&2; exit 1; fi

setup: env rust ## Install everything: .env, UI packages, Rust crates
	cd web && $(BUN) install
	$(CARGO) fetch

## --- Docker --------------------------------------------------------------

up: ## Start Postgres and Keycloak in the background
	$(COMPOSE) up -d --wait db keycloak

stack: ## Run the whole stack in Docker (Postgres, Keycloak, app on :3000)
	$(COMPOSE) up --build

down: ## Stop the containers (data is kept)
	$(COMPOSE) down

logs: ## Follow the container logs
	$(COMPOSE) logs -f

reset: ## Stop the containers and DELETE their data (database, models)
	$(COMPOSE) down -v

## --- Run -----------------------------------------------------------------

web: ## Build the UI into web/dist
	cd web && $(BUN) install && $(BUN) run build

watch: ## Rebuild the UI on every change (keep it running)
	cd web && $(BUN) run watch

run: env rust up web ## Build the UI and run the server on :3000
	$(CARGO) run

dev: env rust up ## UI watch + server together; Ctrl+C stops both
	cd web && $(BUN) install
	@(cd web && exec $(BUN) run watch) & watch_pid=$$!; \
	trap 'kill $$watch_pid 2>/dev/null' EXIT INT TERM; \
	until [ -f web/dist/index.html ]; do sleep 1; done; \
	$(CARGO) run

seed: ## Fill the database with demo data (app must be running)
	./scripts/seed-demo.sh

token: ## Print a dev access token (USER_NAME=ala|bartek|celina)
	@./scripts/dev-token.sh $(USER_NAME)

## --- Quality -------------------------------------------------------------

test: env rust ## Rust API integration tests (starts Postgres)
	$(COMPOSE) up -d --wait db
	$(CARGO) test

e2e-install: ## Install Playwright and Chromium for the UI tests
	cd e2e && npm ci && npx playwright install chromium

e2e: ## Playwright UI tests (app must be running: make run, once make e2e-install)
	cd e2e && npx playwright test

fmt: ## Format the Rust code
	$(CARGO) fmt

lint: rust ## What CI checks: rustfmt, clippy, UI type check and lint
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets -- -D warnings
	cd web && $(BUN) run typecheck && $(BUN) run lint

check: lint web test ## Everything CI runs except the UI tests

clean: ## Remove build output (target/, web/dist)
	$(CARGO) clean
	rm -rf web/dist
