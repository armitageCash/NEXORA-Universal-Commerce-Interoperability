-- 0006 · Defensa en profundidad: RLS activado y sin acceso para roles de Supabase expuestos.
-- registry-api se conecta con un rol propio (ver docs/adr/0002). El frontend nunca consulta Postgres.

do $$
declare t record;
begin
  for t in select tablename from pg_tables where schemaname = 'registry' loop
    execute format('alter table registry.%I enable row level security', t.tablename);
  end loop;
end $$;

do $$
begin
  if exists (select 1 from pg_roles where rolname = 'anon') then
    revoke all on schema registry from anon;
    revoke all on all tables in schema registry from anon;
    revoke all on all sequences in schema registry from anon;
    revoke execute on all functions in schema registry from anon;
  end if;
  if exists (select 1 from pg_roles where rolname = 'authenticated') then
    revoke all on schema registry from authenticated;
    revoke all on all tables in schema registry from authenticated;
    revoke all on all sequences in schema registry from authenticated;
    revoke execute on all functions in schema registry from authenticated;
  end if;
end $$;
revoke all on schema registry from public;
