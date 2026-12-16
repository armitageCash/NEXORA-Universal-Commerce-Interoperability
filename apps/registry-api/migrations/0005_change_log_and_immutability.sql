-- 0005 · Bitácora de cambios encadenada por hash, checkpoints firmados, auditoría e inmutabilidad.

create sequence registry.change_log_seq as bigint;

create table registry.change_log (
  seq         bigint primary key,
  kind        registry.change_kind not null,
  entity_id   uuid,                                   -- sin FK: el historial sobrevive a la entidad
  ncp_id      text not null,
  ref_digest  text,
  payload     jsonb not null default '{}'::jsonb,
  prev_hash   text not null,
  entry_hash  text not null,
  created_at  timestamptz not null default now()
);
create index change_log_ncp_id_idx on registry.change_log (ncp_id, seq);

-- entry_hash = sha256( prev_hash '|' seq '|' kind '|' ncp_id '|' coalesce(ref_digest,'') ), en hex.
-- La fórmula es parte del contrato de federación (NCP-0004 §B.8): los pares la recomputan.
create function registry.change_log_chain() returns trigger
language plpgsql as $$
declare prev text;
begin
  perform pg_advisory_xact_lock(hashtext('registry.change_log'));   -- serializa para que el orden de commit = orden de seq
  new.seq := nextval('registry.change_log_seq');
  select entry_hash into prev from registry.change_log order by seq desc limit 1;
  new.prev_hash  := coalesce(prev, repeat('0', 64));
  new.entry_hash := encode(sha256(convert_to(
      new.prev_hash || '|' || new.seq::text || '|' || new.kind::text || '|' || new.ncp_id || '|' || coalesce(new.ref_digest, ''),
      'UTF8')), 'hex');
  return new;
end $$;
create trigger change_log_chain_trg
  before insert on registry.change_log
  for each row execute function registry.change_log_chain();

create function registry.forbid_mutation() returns trigger
language plpgsql as $$
begin
  raise exception 'NCP_IMMUTABLE: % en registry.% no está permitido', tg_op, tg_table_name
    using errcode = '42501';
end $$;

create trigger change_log_immutable
  before update or delete on registry.change_log
  for each row execute function registry.forbid_mutation();
create trigger attestations_immutable
  before update or delete on registry.attestations
  for each row execute function registry.forbid_mutation();
create trigger manifest_versions_no_delete
  before delete on registry.manifest_versions
  for each row execute function registry.forbid_mutation();
create trigger keysets_no_delete
  before delete on registry.keysets
  for each row execute function registry.forbid_mutation();

-- Manifiestos y key sets: solo puede cambiar `status` (current → superseded/expired).
create function registry.only_status_mutable() returns trigger
language plpgsql as $$
begin
  if to_jsonb(new) - 'status' is distinct from to_jsonb(old) - 'status' then
    raise exception 'NCP_IMMUTABLE: solo "status" es modificable en registry.%', tg_table_name
      using errcode = '42501';
  end if;
  return new;
end $$;
create trigger manifest_versions_status_only
  before update on registry.manifest_versions
  for each row execute function registry.only_status_mutable();
create trigger keysets_status_only
  before update on registry.keysets
  for each row execute function registry.only_status_mutable();

-- Checkpoints firmados de la bitácora (los consumen los pares).
create table registry.checkpoints (
  id          uuid primary key default gen_random_uuid(),
  seq_upto    bigint not null unique references registry.change_log(seq),
  root_hash   text not null,                         -- entry_hash de la entrada `seq_upto`
  payload     jsonb not null,
  signatures  jsonb not null,
  created_at  timestamptz not null default now()
);
create trigger checkpoints_immutable
  before update or delete on registry.checkpoints
  for each row execute function registry.forbid_mutation();

create table registry.audit_log (
  id         bigint generated always as identity primary key,
  at         timestamptz not null default now(),
  actor_id   uuid,
  action     text not null,
  entity_id  uuid,
  detail     jsonb not null default '{}'::jsonb
);
create trigger audit_log_immutable
  before update or delete on registry.audit_log
  for each row execute function registry.forbid_mutation();

-- Vencimiento: los manifiestos caducan solos (NCP-0004 §B.5). Lo invoca un worker (rdd-jobs) o pg_cron.
create function registry.expire_stale(p_now timestamptz default now()) returns integer
language plpgsql as $$
declare n integer := 0; r record;
begin
  for r in
    select mv.id, mv.entity_id, e.ncp_id, mv.digest
    from registry.manifest_versions mv
    join registry.entities e on e.id = mv.entity_id
    where mv.status = 'current' and mv.expires_at <= p_now
    for update of mv
  loop
    update registry.manifest_versions set status = 'expired' where id = r.id;
    update registry.entities
       set status = 'expired', updated_at = now()
     where id = r.entity_id and status in ('verified', 'listed');
    update registry.search_index set listed = false, updated_at = now() where entity_id = r.entity_id;
    insert into registry.change_log (kind, entity_id, ncp_id, ref_digest)
      values ('manifest.expired', r.entity_id, r.ncp_id, r.digest);
    n := n + 1;
  end loop;
  return n;
end $$;
