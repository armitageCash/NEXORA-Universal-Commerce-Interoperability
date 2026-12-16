# ADR-0001 — Stack: rdd, Supabase Postgres y Vue con TanStack

**Estado:** Aceptada · **Fecha:** 2026-12-13

## Contexto
La especificación (sección 25) propone Rust para el gateway, PostgreSQL para el registro y TypeScript para SDK y MCP, sin obligar a ningún stack. Para la implementación de referencia del Registry se decidió:

-   **Backend:** el framework `rdd` (Rust, Axum por defecto, DDD en cuatro capas por módulo, CLI con scaffold y migraciones).
-   **Base de datos:** PostgreSQL gestionado por Supabase, con el adaptador `rdd-postgres`.
-   **Frontend del Registry:** Vue 3 con TanStack (Query, Router y Table). Es provisional y se define más adelante.

## Decisión
Se adopta ese stack para `apps/registry-api` y `apps/registry-web`. `rdd` fija MSRV 1.94 y edición 2024, y el workspace los hereda.

## Consecuencias
-   El dominio de cada módulo no conoce HTTP ni SQL (principio P2 de rdd); la lógica compartida con otros componentes de NEXORA vive en `crates/ncp-core`.
-   Supabase se usa **solo como PostgreSQL gestionado**. Auth de Supabase es opcional (emite JWT que `registry-api` valida); no se usan PostgREST ni supabase-js desde el frontend.
-   El framework `rdd` es una dependencia joven: se fija con `Cargo.lock` y las suposiciones de API están marcadas en el README como pendientes de verificar.
-   El protocolo sigue siendo agnóstico: otro registro puede implementarse en Node.js + PostgreSQL o Rust + MongoDB (sección 23.1).
