-- 0001 · Esquema `registry`, extensiones, tipos y configuración de la instancia.
-- Un despliegue = un registro (una instancia = una base). Ver docs/adr/0003-un-registro-por-base.md

create schema if not exists extensions;
create extension if not exists pg_trgm with schema extensions;

create schema if not exists registry;
comment on schema registry is
  'NEXORA Registry (NCP-0004). Solo accede registry-api; el frontend nunca habla con Postgres directamente.';

create type registry.visibility        as enum ('public', 'private');
create type registry.entity_type       as enum ('business', 'individual', 'organization');
create type registry.entity_status     as enum ('submitted', 'verified', 'listed', 'suspended', 'expired', 'withdrawn');
create type registry.publisher_role    as enum ('owner', 'publisher', 'viewer');
create type registry.doc_status        as enum ('current', 'superseded', 'expired');
create type registry.key_status        as enum ('pending', 'active', 'retired', 'revoked');
create type registry.challenge_method  as enum ('dns_txt', 'well_known');
create type registry.challenge_status  as enum ('pending', 'verified', 'failed', 'expired');
create type registry.peer_status       as enum ('active', 'paused', 'blocked');
create type registry.change_kind       as enum (
  'entity.created', 'entity.updated', 'entity.suspended', 'entity.withdrawn',
  'manifest.updated', 'manifest.expired',
  'keyset.updated', 'key.revoked'
);

-- Configuración de la instancia (una sola fila).
create table registry.instance (
  singleton         boolean primary key default true check (singleton),
  registry_id       text        not null,                       -- identificador del operador (p. ej. su dominio)
  display_name      text        not null,
  visibility        registry.visibility not null default 'public',
  min_trust_level   smallint    not null default 0 check (min_trust_level between 0 and 4),
  accepted_profiles text[]      not null default array['SIG-C1','SIG-H1','SIG-P1','SIG-H2','SIG-A1'],
  signature_policy  jsonb       not null default '{}'::jsonb,   -- perfil mínimo por nivel T0–T4 (Anexo A.7)
  created_at        timestamptz not null default now()
);
comment on column registry.instance.registry_id is 'Identificador del operador; aparece en atestaciones y checkpoints.';
