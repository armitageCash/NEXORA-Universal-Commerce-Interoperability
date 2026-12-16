-- 0003 · Versiones inmutables de manifiestos, key sets, claves y atestaciones.

create table registry.manifest_versions (
  id                     uuid primary key default gen_random_uuid(),
  entity_id              uuid not null references registry.entities(id) on delete restrict,
  sequence               bigint not null check (sequence >= 1),
  digest                 text not null check (digest ~ '^sha256:[0-9a-f]{64}$'),
  manifest               jsonb not null,                       -- manifiesto completo, con `signatures`
  signature_profile      text not null,
  signature_algs         text[] not null,
  pq_signatures          smallint not null default 0 check (pq_signatures >= 0),
  issued_at              timestamptz not null,
  expires_at             timestamptz not null,
  received_at            timestamptz not null default now(),
  verification           jsonb not null,                       -- resultado de Anexo A.10.2
  trust_level_at_receipt smallint not null check (trust_level_at_receipt between 0 and 4),
  status                 registry.doc_status not null default 'current',
  source                 text not null default 'publish' check (source in ('publish', 'crawl', 'federation')),
  unique (entity_id, sequence),
  unique (entity_id, digest),
  check (expires_at > issued_at)
);
create unique index manifest_versions_one_current
  on registry.manifest_versions (entity_id) where status = 'current';
create index manifest_versions_expiry_idx
  on registry.manifest_versions (expires_at) where status = 'current';

alter table registry.entities
  add constraint entities_current_manifest_fk
  foreign key (current_manifest_id) references registry.manifest_versions(id)
  deferrable initially deferred;

-- Anti-rollback (Anexo A.11): `sequence` estrictamente creciente por entidad.
create function registry.enforce_manifest_sequence() returns trigger
language plpgsql as $$
declare last_seq bigint;
begin
  select max(sequence) into last_seq from registry.manifest_versions where entity_id = new.entity_id;
  if last_seq is not null and new.sequence <= last_seq then
    raise exception 'NCP_SIG_ROLLBACK: sequence % no supera la última vista (%)', new.sequence, last_seq
      using errcode = '23514';
  end if;
  return new;
end $$;
create trigger manifest_versions_sequence
  before insert on registry.manifest_versions
  for each row execute function registry.enforce_manifest_sequence();

-- Key sets
create table registry.keysets (
  id           uuid primary key default gen_random_uuid(),
  entity_id    uuid not null references registry.entities(id) on delete restrict,
  sequence     bigint not null check (sequence >= 1),
  digest       text not null check (digest ~ '^sha256:[0-9a-f]{64}$'),
  keyset       jsonb not null,
  issued_at    timestamptz not null,
  expires_at   timestamptz not null,
  received_at  timestamptz not null default now(),
  verification jsonb not null,
  status       registry.doc_status not null default 'current',
  unique (entity_id, sequence),
  unique (entity_id, digest),
  check (expires_at > issued_at)
);
create unique index keysets_one_current on registry.keysets (entity_id) where status = 'current';

create function registry.enforce_keyset_sequence() returns trigger
language plpgsql as $$
declare last_seq bigint;
begin
  select max(sequence) into last_seq from registry.keysets where entity_id = new.entity_id;
  if last_seq is not null and new.sequence <= last_seq then
    raise exception 'NCP_SIG_ROLLBACK: keyset sequence % no supera la última vista (%)', new.sequence, last_seq
      using errcode = '23514';
  end if;
  return new;
end $$;
create trigger keysets_sequence
  before insert on registry.keysets
  for each row execute function registry.enforce_keyset_sequence();

-- Claves (proyección del key set vigente; el historial vive en `keysets`).
create table registry.keys (
  entity_id         uuid not null references registry.entities(id) on delete restrict,
  kid               text not null check (kid ~ '^ncp:key:sha256:[A-Za-z0-9_-]{43}$'),
  keyset_id         uuid not null references registry.keysets(id) on delete restrict,
  kty               text not null,
  alg               text not null,
  purposes          text[] not null check (purposes <@ array['manifest','operation','event','attestation','keyset']),
  status            registry.key_status not null,
  not_before        timestamptz,
  not_after         timestamptz,
  retired_at        timestamptz,
  revoked_at        timestamptz,
  compromised_since timestamptz,
  revoke_reason     text check (revoke_reason in ('keyCompromise','superseded','cessation','cryptoDeprecated')),
  public_jwk        jsonb not null,
  updated_at        timestamptz not null default now(),
  primary key (entity_id, kid),
  check (status <> 'revoked' or (revoked_at is not null and revoke_reason is not null)),
  check (status <> 'retired' or retired_at is not null)
);
create index keys_active_idx on registry.keys (entity_id) where status in ('pending', 'active');

-- Atestaciones del registro (Anexo A.12): "recibí y verifiqué esto en esta fecha".
create table registry.attestations (
  id                  uuid primary key default gen_random_uuid(),
  entity_id           uuid not null references registry.entities(id) on delete restrict,
  manifest_version_id uuid not null references registry.manifest_versions(id) on delete restrict,
  keyset_digest       text check (keyset_digest ~ '^sha256:[0-9a-f]{64}$'),
  payload             jsonb not null,
  signatures          jsonb not null,
  issued_at           timestamptz not null default now()
);
create index attestations_manifest_idx on registry.attestations (manifest_version_id);
