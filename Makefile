.DEFAULT_GOAL := help
.PHONY: help init db-up db-down migrate api web test lint fmt schemas site site-check

help: ## Muestra esta ayuda
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*?## "}{printf "  \033[36m%-12s\033[0m %s\n",$$1,$$2}'

init: ## Inicializa el repositorio (git, dependencias, .env)
	./scripts/init.sh

db-up: ## Levanta Postgres local (docker compose)
	docker compose -f infra/docker/docker-compose.yml up -d

db-down: ## Detiene Postgres local
	docker compose -f infra/docker/docker-compose.yml down

migrate: ## Aplica migraciones SQL con rdd (usa DATABASE_URL)
	cd apps/registry-api && rdd migrate

api: ## Ejecuta registry-api con rdd
	cd apps/registry-api && rdd run

web: ## Ejecuta el frontend (Vite)
	pnpm dev:web

test: ## Pruebas Rust y TypeScript
	cargo test --workspace
	pnpm test

lint: ## Clippy, rustfmt y typecheck
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	pnpm typecheck

fmt: ## Formatea el código Rust
	cargo fmt --all

schemas: ## Valida JSON Schemas y ejemplos
	pnpm schemas:validate

site: ## Regenera docs/ (GitHub Pages) y rfcs/ desde spec/ (requiere pandoc)
	node scripts/build-site.mjs

site-check: ## Falla si docs/ o rfcs/ no están al día
	node scripts/build-site.mjs --check
