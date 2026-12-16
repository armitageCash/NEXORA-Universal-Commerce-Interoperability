-- Datos de semilla para desarrollo. Se aplica DESPUÉS de las migraciones:
--   psql "$DATABASE_URL" -f supabase/seed/seed.sql
insert into registry.instance (registry_id, display_name, visibility, min_trust_level)
values ('localhost', 'NEXORA Registry (desarrollo)', 'public', 0)
on conflict (singleton) do nothing;
