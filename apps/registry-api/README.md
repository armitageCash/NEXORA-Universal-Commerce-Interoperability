# registry-api

Backend del Registry (NCP-0004), construido con [`rdd`](https://jhonwick20262027-boop.github.io/rukito/index.html) sobre PostgreSQL (Supabase).

## Estado

| Parte | Estado |
|---|---|
| `migrations/` (esquema `registry`) | **Verificado:** se aplica limpio en PostgreSQL 16 y pasa `conformance/registry/sql/smoke.sql` |
| `modules/*/domain` y `application` | **Verificado:** compilan y pasan 33 pruebas unitarias (Rust 1.75, edición 2021, en un crate temporal) |
| `modules/*/infrastructure` y `presentation` | **Pendiente:** se generan con `rdd g module` |
| `main.rs`, `Cargo.toml`, `rdd.toml` | **Sin compilar con rdd:** escritos según RDD-SPEC; ver abajo |

## Primer arranque (una sola vez)

El esqueleto se escribió sin poder ejecutar `rdd` ni compilar con Rust 1.94. Antes de seguir, contraste con el scaffold oficial:

```bash
cargo install rdd-cli
cd /tmp && rdd new ref --database postgres --no-example   # proyecto de referencia
```

Compare con este directorio: nombres de features en `Cargo.toml`, secciones de `rdd.toml`, forma de `main.rs` y de `config/`. Ajuste lo que difiera y haga `cargo build` para fijar `Cargo.lock`.

## Siguiente: capas de infraestructura y presentación

Para cada módulo (`entities`, `manifests`, `keysets`, `federation`):

```bash
rdd g module <nombre>      # no sobrescriba domain/ ni application/ ya escritos
```

-   `infrastructure/`: implementa los puertos (`EntitiesRepository`, `ManifestsRepository`, `EntityPolicyPort`, `ManifestVerifier`) con SQL contra el esquema `registry`.
-   `presentation/`: controllers de la Publisher, Discovery y Federation API (Anexo B.6).
-   `ManifestVerifier` usará `ncp-canon`, `ncp-sign` y `ncp-verify` cuando existan sus implementaciones criptográficas.

## Reglas
-   `domain/` no importa HTTP ni SQL. Un módulo no importa archivos internos de otro: lo compartido vive en `crates/ncp-*`.
-   Una migración aplicada no se edita (adr/0004). El servidor no migra al arrancar: `make migrate`.
-   Conexión a Supabase: directa o pooler en modo sesión (adr/0002).
