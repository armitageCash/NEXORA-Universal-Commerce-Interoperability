-- 0002 · Entidades, publishers (delegación), desafíos de dominio y slugs reservados.

create table registry.reserved_slugs (
  slug   text primary key check (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  reason text not null default 'reserved'
);
insert into registry.reserved_slugs (slug, reason) values
  ('admin','sistema'), ('api','sistema'), ('ncp','sistema'), ('nexora','marca'),
  ('registry','sistema'), ('root','sistema'), ('security','sistema'), ('support','sistema'),
  ('official','suplantación'), ('verified','suplantación'), ('www','sistema');

create table registry.entities (
  id                  uuid primary key default gen_random_uuid(),
  ncp_id              text not null unique
    check (ncp_id ~ '^ncp:entity:[a-z]{2}:(business|individual|organization):[a-z0-9]+(-[a-z0-9]+)*$'),
  entity_type         registry.entity_type not null,
  jurisdiction        text generated always as (upper(split_part(ncp_id, ':', 3))) stored,
  slug                text generated always as (split_part(ncp_id, ':', 5)) stored,
  name                text not null check (char_length(name) between 1 and 200),
  description         text,
  status              registry.entity_status not null default 'submitted',
  status_reason       text,
  trust_level         smallint not null default 0 check (trust_level between 0 and 4),
  home_domain         text check (home_domain is null or home_domain ~ '^[a-z0-9.-]+\.[a-z]{2,}$'),
  pq_required         boolean not null default false,            -- estado sticky (Anexo A.11)
  pq_required_since   timestamptz,
  current_manifest_id uuid,                                      -- FK diferida (0003)
  created_at          timestamptz not null default now(),
  updated_at          timestamptz not null default now(),
  listed_at           timestamptz,
  withdrawn_at        timestamptz,
  check (entity_type::text = split_part(ncp_id, ':', 4)),
  check (char_length(split_part(ncp_id, ':', 5)) between 3 and 63),
  check (not pq_required or pq_required_since is not null)
);
create index entities_status_idx  on registry.entities (status);
create index entities_slug_trgm   on registry.entities using gin (slug extensions.gin_trgm_ops);

create function registry.reject_reserved_slug() returns trigger
language plpgsql as $$
declare v_slug text := split_part(new.ncp_id, ':', 5);   -- las columnas generadas aún no existen en BEFORE INSERT
begin
  if exists (select 1 from registry.reserved_slugs r where r.slug = v_slug)
     and coalesce(current_setting('registry.allow_reserved', true), 'off') <> 'on' then
    raise exception 'NCP_SLUG_RESERVED: el slug "%" está reservado', v_slug
      using errcode = '23514';
  end if;
  return new;
end $$;

create trigger entities_reserved_slug
  before insert on registry.entities
  for each row execute function registry.reject_reserved_slug();

-- Delegación: quién puede publicar por una entidad. `subject_id` es el `sub` del JWT.
create table registry.publishers (
  id          uuid primary key default gen_random_uuid(),
  entity_id   uuid not null references registry.entities(id) on delete restrict,
  subject_id  uuid not null,
  role        registry.publisher_role not null,
  created_by  uuid,
  created_at  timestamptz not null default now(),
  revoked_at  timestamptz
);
create unique index publishers_active_uq
  on registry.publishers (entity_id, subject_id) where revoked_at is null;
create index publishers_subject_idx on registry.publishers (subject_id) where revoked_at is null;

-- Desafíos de verificación de dominio (T1).
create table registry.domain_challenges (
  id           uuid primary key default gen_random_uuid(),
  entity_id    uuid not null references registry.entities(id) on delete cascade,
  domain       text not null check (domain ~ '^[a-z0-9.-]+\.[a-z]{2,}$'),
  method       registry.challenge_method not null,
  token        text not null,
  status       registry.challenge_status not null default 'pending',
  created_at   timestamptz not null default now(),
  expires_at   timestamptz not null default now() + interval '7 days',
  verified_at  timestamptz,
  check (status <> 'verified' or verified_at is not null)
);
create index domain_challenges_entity_idx on registry.domain_challenges (entity_id, status);

-- Similitud de slugs contra typosquatting (se usa al registrar una entidad).
create function registry.similar_slugs(p_slug text, p_threshold real default 0.6)
returns table (ncp_id text, similarity real)
language sql stable as $$
  select e.ncp_id, extensions.similarity(e.slug, p_slug)
  from registry.entities e
  where e.status <> 'withdrawn'
    and extensions.similarity(e.slug, p_slug) >= p_threshold
  order by 2 desc
$$;
