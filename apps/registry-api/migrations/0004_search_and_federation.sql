-- 0004 · Índice de búsqueda y estado de federación.

create table registry.search_index (
  entity_id    uuid primary key references registry.entities(id) on delete cascade,
  name         text not null,
  description  text,
  jurisdiction text not null,
  profiles     text[] not null default '{}',
  operations   text[] not null default '{}',
  languages    text[] not null default '{}',
  currencies   text[] not null default '{}',
  locations    jsonb  not null default '[]'::jsonb,
  trust_level  smallint not null check (trust_level between 0 and 4),
  listed       boolean not null default false,
  updated_at   timestamptz not null default now(),
  tsv          tsvector generated always as (
                 to_tsvector('simple', coalesce(name, '') || ' ' || coalesce(description, ''))
               ) stored
);
create index search_index_tsv_idx        on registry.search_index using gin (tsv);
create index search_index_profiles_idx   on registry.search_index using gin (profiles);
create index search_index_operations_idx on registry.search_index using gin (operations);
create index search_index_name_trgm      on registry.search_index using gin (name extensions.gin_trgm_ops);
create index search_index_listed_idx     on registry.search_index (jurisdiction, trust_level) where listed;

-- Pares (otros registros) a los que se sigue o se confía.
create table registry.peers (
  id                 uuid primary key default gen_random_uuid(),
  registry_id        text not null unique,
  base_url           text not null check (base_url ~ '^https://'),
  status             registry.peer_status not null default 'active',
  follow             boolean not null default true,
  trust_floor        smallint not null default 1 check (trust_floor between 0 and 4),
  accepted_profiles  text[],
  last_seq           bigint not null default 0,
  last_synced_at     timestamptz,
  policy             jsonb not null default '{}'::jsonb,
  created_at         timestamptz not null default now()
);

-- Procedencia de lo importado: siempre se re-verifica localmente (NCP-0004 §B.8).
create table registry.imported_refs (
  peer_id      uuid not null references registry.peers(id) on delete cascade,
  remote_seq   bigint not null,
  kind         registry.change_kind not null,
  ncp_id       text not null,
  digest       text,
  verified     boolean not null,
  verification jsonb,
  received_at  timestamptz not null default now(),
  primary key (peer_id, remote_seq)
);
create index imported_refs_ncp_id_idx on registry.imported_refs (ncp_id);
