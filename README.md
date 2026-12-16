# NEXORA — Universal Commerce Interoperability

Infraestructura abierta de interoperabilidad comercial: un protocolo (**NCP**, *Nexora Commerce Protocol*) para que cualquier negocio declare qué puede hacer y cualquier aplicación o agente lo descubra, lo verifique y opere con él.

> **Estado: borrador experimental (0.1.0).** No es un estándar ratificado ni está listo para producción.

## Qué hay en este repositorio

| Parte | Descripción |
|---|---|
| [`spec/`](spec/) | Documento fundacional: la especificación completa (fuente de verdad) |
| [`rfcs/`](rfcs/) | NCP-0000 … NCP-0013, vista derivada y generada de `spec/` |
| [`docs/`](docs/) | Sitio de **GitHub Pages** con las RFC, referencias cruzadas y búsqueda (generado) |
| [`apps/registry-api`](apps/registry-api/) | Backend del Registry: **rdd** (Rust) + PostgreSQL (**Supabase**) |
| [`apps/registry-web`](apps/registry-web/) | Consola web provisional: **Vue 3 + TanStack** (Query, Router, Table) |
| [`crates/`](crates/) | Librerías Rust compartidas: registro de algoritmos, perfiles de firma, identificadores, reglas de verificación |
| [`packages/`](packages/) | SDK, cliente del Registry y esquemas en TypeScript |
| [`schemas/`](schemas/) · [`examples/`](examples/) | JSON Schemas normativos y ejemplos |
| [`conformance/`](conformance/) | Suite de conformidad (hoy: prueba de humo del esquema SQL) |
| [`adr/`](adr/) | Decisiones de arquitectura del repositorio |

## Empezar

Requisitos: Git, Node ≥ 22, pnpm 12, Rust ≥ 1.94 con [`rdd`](https://jhonwick20262027-boop.github.io/rukito/index.html) (`cargo install rdd-cli`), Docker, y pandoc (solo para regenerar el sitio).

```bash
./scripts/init.sh        # git init, .env, dependencias y comprobaciones
make db-up && make migrate
make web                 # frontend en http://localhost:5173
make help                # todos los comandos
```

Antes del primer arranque de `registry-api` lea [`apps/registry-api/README.md`](apps/registry-api/README.md): el esqueleto del backend debe contrastarse una vez con `rdd new`.

## Publicar la especificación en GitHub Pages

1.  Suba el repositorio a GitHub.
2.  *Settings → Pages → Build and deployment → Deploy from a branch → `main` / `/docs`*.
3.  Para regenerar tras editar `spec/`: `make site` (requiere pandoc) y *commit* de `docs/` y `rfcs/`. La CI falla si quedaron desactualizados.

## Qué está verificado y qué no

Esta estructura se construyó y probó en un entorno sin el toolchain de Rust 1.94 ni acceso a `rdd`.

| Verificado | Cómo |
|---|---|
| Migraciones SQL (`apps/registry-api/migrations`) y prueba de humo | PostgreSQL 16 real, todas las aserciones pasan |
| Crates `ncp-*` (28 pruebas) y dominio/aplicación de `registry-api` (33 pruebas) | Rust 1.75 con edición 2021 en un workspace temporal; el hash de la bitácora coincide byte a byte con el trigger SQL |
| Frontend (typecheck, 21 pruebas con TanStack Router/Query/Table, build) | pnpm 12.29, Vite 8, Vue 3.5 |
| JSON Schemas, ejemplos y casos inválidos | Ajv 2020-12 en modo estricto |
| Sitio de la especificación: 854 enlaces internos sin romper, modo `--check` | pandoc 3.1 |

| **No** verificado | Qué falta |
|---|---|
| `registry-api` contra `rdd` real (Rust 1.94, edición 2024) | Contrastar `Cargo.toml`, `rdd.toml` y `main.rs` con `rdd new` y generar `infrastructure/` y `presentation/` |
| Criptografía de firmas | Los crates `ncp-canon`, `ncp-sign` y `ncp-verify` definen contratos y reglas; falta JCS, Ed25519 y ML-DSA reales y los vectores de `conformance/signatures/` |
| Dockerfile, CI en GitHub, Supabase real | Se escribieron sin ejecutarse |
| Estados de estándares (RFC 9964, FIPS 206, borradores) | Ver Anexo A.17 de la especificación |

## Licencias
Propuesta pendiente de validación legal: especificación bajo CC-BY-4.0, código bajo Apache-2.0. Ver [`LICENSES/`](LICENSES/).
