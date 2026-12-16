# Supabase

Supabase se usa **solo como PostgreSQL gestionado** (adr/0001). Este directorio contiene configuración y semilla; **no contiene migraciones** (adr/0004): la única fuente es `apps/registry-api/migrations/`, aplicada con `rdd migrate`.

## Proyecto en la nube
1.  Cree el proyecto en Supabase y copie la cadena de conexión desde el botón *Connect*.
2.  Para un backend persistente use **conexión directa** o el **pooler en modo sesión (5432)**. No use el modo transacción (6543): no admite sentencias preparadas ni bloqueos de sesión (adr/0002).
3.  `DATABASE_URL=… make migrate`, y después `psql "$DATABASE_URL" -f supabase/seed/seed.sql`.
4.  Cree un rol de mínimo privilegio para `registry-api` (con permisos sobre el esquema `registry`) y úselo en `DATABASE_URL`. Las tablas tienen RLS activado y `anon`/`authenticated` sin acceso.

## Desarrollo local
Lo más simple es Postgres con Docker: `make db-up && make migrate`. Si prefiere el stack local de Supabase, ejecute `supabase init` en este directorio (genera `config.toml`) y `supabase start`; use la URL de base de datos que imprime.

## Auth (opcional)
`registry-api` valida JWT (`sub` = identidad del publisher). Puede emitirlos Supabase Auth u otro proveedor OIDC (`JWT_ISSUER`, `JWT_JWKS_URL` en `.env`).
