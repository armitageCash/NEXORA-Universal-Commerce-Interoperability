-- Prueba de humo del esquema `registry` (se ejecuta tras aplicar las migraciones, sobre una base vacía).
--   psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f conformance/registry/sql/smoke.sql
-- Todo ocurre dentro de una transacción que termina en ROLLBACK.
\set ON_ERROR_STOP on
begin;

create function pg_temp.expect_error(stmt text, needle text) returns void
language plpgsql as $$
begin
  begin
    execute stmt;
  exception when others then
    if position(needle in sqlerrm) = 0 then
      raise exception 'error inesperado: "%" (se esperaba "%")', sqlerrm, needle;
    end if;
    return;
  end;
  raise exception 'se esperaba un error con "%" en: %', needle, stmt;
end $$;

create function pg_temp.assert(cond boolean, msg text) returns void
language plpgsql as $$
begin
  if cond is not true then raise exception 'ASSERT FALLÓ: %', msg; end if;
end $$;

-- 0. Base vacía (el vector de hash de abajo depende de ello)
select pg_temp.assert((select count(*) from registry.change_log) = 0, 'la bitácora debe estar vacía');

-- 1. Vector de hash compartido con Rust (federation::change_log::rust_matches_sql_trigger)
insert into registry.change_log (kind, ncp_id, ref_digest)
values ('manifest.updated', 'ncp:entity:co:business:hotel-caribe', 'sha256:' || repeat('a', 64));
select pg_temp.assert(
  (select entry_hash from registry.change_log where seq = (select min(seq) from registry.change_log))
    = '8e85889cbe15b104d3503aae0aec4c99ebbf4e4c0c97f7eff772ffdd7a243ee0',
  'entry_hash del primer vector');

-- 2. Entidades
insert into registry.entities (ncp_id, entity_type, name, status)
values ('ncp:entity:co:business:hotel-caribe', 'business', 'Hotel Caribe', 'listed');
select pg_temp.assert((select jurisdiction || '/' || slug from registry.entities) = 'CO/hotel-caribe', 'columnas generadas');
select pg_temp.expect_error($$insert into registry.entities (ncp_id, entity_type, name) values ('ncp:entity:co:business:admin','business','x')$$, 'NCP_SLUG_RESERVED');
select pg_temp.expect_error($$insert into registry.entities (ncp_id, entity_type, name) values ('ncp:entity:co:business:otro-hotel','individual','x')$$, 'check constraint');
select pg_temp.expect_error($$insert into registry.entities (ncp_id, entity_type, name) values ('ncp:entity:co:business:Mayus','business','x')$$, 'check constraint');
select pg_temp.expect_error($$insert into registry.entities (ncp_id, entity_type, name) values ('ncp:entity:co:business:hotel-caribe','business','dup')$$, 'duplicate key');
select pg_temp.assert((select count(*) from registry.similar_slugs('hotel-carib')) = 1, 'similitud detecta typosquatting');
set local registry.allow_reserved = 'on';
insert into registry.entities (ncp_id, entity_type, name) values ('ncp:entity:co:organization:nexora','organization','Nexora');
reset registry.allow_reserved;

-- 3. Manifiestos: secuencia monótona, inmutabilidad, una sola versión vigente
insert into registry.manifest_versions (entity_id, sequence, digest, manifest, signature_profile, signature_algs, pq_signatures, issued_at, expires_at, verification, trust_level_at_receipt)
select id, 1, 'sha256:' || repeat('a', 64), '{}', 'SIG-H1', '{Ed25519,ML-DSA-65}', 1, now() - interval '2 days', now() - interval '1 day', '{"verified":true}', 1
from registry.entities where slug = 'hotel-caribe';
select pg_temp.expect_error($$insert into registry.manifest_versions (entity_id, sequence, digest, manifest, signature_profile, signature_algs, issued_at, expires_at, verification, trust_level_at_receipt)
  select id, 1, 'sha256:' || repeat('b', 64), '{}', 'SIG-C1', '{Ed25519}', now(), now() + interval '1 day', '{}', 0 from registry.entities where slug = 'hotel-caribe'$$, 'NCP_SIG_ROLLBACK');
select pg_temp.expect_error($$update registry.manifest_versions set manifest = '{"x":1}'$$, 'NCP_IMMUTABLE');
select pg_temp.expect_error($$delete from registry.manifest_versions$$, 'NCP_IMMUTABLE');

-- 4. Vencimiento automático
insert into registry.search_index (entity_id, name, jurisdiction, trust_level, listed)
select id, name, jurisdiction, 1, true from registry.entities where slug = 'hotel-caribe';
select pg_temp.assert(registry.expire_stale() = 1, 'expire_stale marca 1 manifiesto');
select pg_temp.assert((select status::text from registry.entities where slug = 'hotel-caribe') = 'expired', 'entidad expirada');
select pg_temp.assert((select listed from registry.search_index) = false, 'sale del índice de búsqueda');
select pg_temp.assert((select status::text from registry.manifest_versions) = 'expired', 'manifiesto expirado');

-- 5. Bitácora: cadena íntegra e inmutable
select pg_temp.assert(
  (select bool_and(entry_hash = encode(sha256(convert_to(prev_hash || '|' || seq || '|' || kind || '|' || ncp_id || '|' || coalesce(ref_digest, ''), 'UTF8')), 'hex')) from registry.change_log),
  'entry_hash recomputable');
select pg_temp.assert(
  (select bool_and(prev_hash = coalesce(prev_calc, repeat('0', 64)))
     from (select prev_hash, lag(entry_hash) over (order by seq) as prev_calc from registry.change_log) t),
  'enlace prev_hash');
select pg_temp.expect_error($$update registry.change_log set ncp_id = 'x'$$, 'NCP_IMMUTABLE');
select pg_temp.expect_error($$delete from registry.change_log$$, 'NCP_IMMUTABLE');

-- 6. Claves
insert into registry.keysets (entity_id, sequence, digest, keyset, issued_at, expires_at, verification)
select id, 1, 'sha256:' || repeat('c', 64), '{}', now(), now() + interval '1 day', '{}' from registry.entities where slug = 'hotel-caribe';
select pg_temp.expect_error($$insert into registry.keys (entity_id, kid, keyset_id, kty, alg, purposes, status, revoked_at, public_jwk)
  select e.id, 'ncp:key:sha256:' || repeat('A', 43), k.id, 'OKP', 'Ed25519', '{manifest}', 'revoked', now(), '{}'
  from registry.entities e join registry.keysets k on k.entity_id = e.id where e.slug = 'hotel-caribe'$$, 'check constraint');
select pg_temp.expect_error($$insert into registry.keys (entity_id, kid, keyset_id, kty, alg, purposes, status, public_jwk)
  select e.id, 'ncp:key:sha256:' || repeat('A', 43), k.id, 'OKP', 'Ed25519', '{pagos}', 'active', '{}'
  from registry.entities e join registry.keysets k on k.entity_id = e.id where e.slug = 'hotel-caribe'$$, 'check constraint');

-- 7. Delegación: un solo publisher activo por (entidad, sujeto)
insert into registry.publishers (entity_id, subject_id, role)
select id, '00000000-0000-0000-0000-000000000001', 'owner' from registry.entities where slug = 'hotel-caribe';
select pg_temp.expect_error($$insert into registry.publishers (entity_id, subject_id, role)
  select id, '00000000-0000-0000-0000-000000000001', 'publisher' from registry.entities where slug = 'hotel-caribe'$$, 'duplicate key');

-- 8. Defensa en profundidad: RLS activo en todas las tablas
select pg_temp.assert((select bool_and(rowsecurity) from pg_tables where schemaname = 'registry'), 'RLS activado en todas las tablas');

rollback;
\echo 'smoke.sql: todas las comprobaciones pasaron'
