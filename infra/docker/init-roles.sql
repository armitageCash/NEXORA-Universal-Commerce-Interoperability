-- Simula los roles de Supabase para que las migraciones se comporten igual que en producción.
create role anon nologin;
create role authenticated nologin;
