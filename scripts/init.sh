#!/usr/bin/env bash
# Inicializa el repositorio: git, .env, dependencias y comprobaciones.
# Uso: ./scripts/init.sh [--no-install]
set -euo pipefail
cd "$(dirname "$0")/.."

say() { printf '\033[1;36m==>\033[0m %s\n' "$*"; }
need() { command -v "$1" >/dev/null 2>&1; }

say "Comprobando herramientas"
missing=()
for t in git node pnpm; do need "$t" || missing+=("$t"); done
if ((${#missing[@]})); then
  echo "Faltan: ${missing[*]}"
  echo "  Node >= 22 (ver .node-version) y pnpm (corepack enable; corepack prepare pnpm@12.29.0 --activate)"
  exit 1
fi
need cargo   || echo "  (aviso) Rust no encontrado: https://rustup.rs  (se requiere >= 1.94)"
need rdd     || echo "  (aviso) rdd no encontrado: cargo install rdd-cli"
need pandoc  || echo "  (aviso) pandoc no encontrado: solo se necesita para 'make site'"
need docker  || echo "  (aviso) docker no encontrado: solo se necesita para 'make db-up'"

if [ ! -d .git ]; then
  say "Inicializando git"
  git init -q -b main
fi

if [ ! -f .env ]; then
  say "Creando .env desde .env.example"
  cp .env.example .env
fi

if [ "${1:-}" != "--no-install" ]; then
  say "Instalando dependencias de Node"
  pnpm install
fi

say "Validando esquemas"
pnpm schemas:validate

if need cargo; then
  rv=$(rustc --version | awk '{print $2}'); maj=${rv%%.*}; min=${rv#*.}; min=${min%%.*}
  if [ "$maj" -gt 1 ] || [ "$min" -ge 94 ]; then
    say "Probando crates compartidos (ncp-*)"
    cargo test -p ncp-core -p ncp-canon -p ncp-sign -p ncp-verify
  else
    echo "  (aviso) Rust $rv < 1.94 (MSRV del workspace): se omiten las pruebas Rust. Ejecute: rustup update stable"
  fi
fi

cat <<'MSG'

Listo. Siguientes pasos:
  1. git add -A && git commit -m "chore: estructura inicial del monorepo"
  2. Base de datos local:   make db-up && make migrate
  3. API (rdd):             make api        (ver apps/registry-api/README.md antes del primer arranque)
  4. Frontend:              make web
  5. Sitio de la spec:      make site       (GitHub Pages: Settings > Pages > main /docs)
MSG
