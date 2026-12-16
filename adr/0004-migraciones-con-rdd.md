# ADR-0004 — Migraciones solo con `rdd migrate`

**Estado:** Aceptada · **Fecha:** 2026-12-13

## Contexto
Supabase CLI maneja migraciones en `supabase/migrations/` con marcas de tiempo; `rdd` usa `migrations/` con archivos secuenciales (`0001_*.sql`) y el historial `_sqlx_migrations`. Mantener ambos produce dos fuentes de verdad.

## Decisión
La **única** fuente de migraciones es `apps/registry-api/migrations/`, aplicada con `rdd migrate` (paso explícito antes de desplegar; el servidor no migra al arrancar). No se usa `supabase db push`. El directorio `supabase/` solo contiene configuración y datos de semilla.

## Consecuencias
-   Las migraciones son SQL estándar de PostgreSQL, sin dependencias de objetos propios de Supabase (usan `extensions` con `create schema if not exists`), así que funcionan igual en Postgres local, en Docker y en Supabase.
-   Una migración aplicada no se edita: se añade una nueva. Mientras el proyecto no tenga despliegues, las migraciones iniciales se pueden corregir en su lugar.
-   Las migraciones se prueban en CI contra PostgreSQL real.
