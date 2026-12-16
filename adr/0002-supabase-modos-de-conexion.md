# ADR-0002 — Modos de conexión de Supabase

**Estado:** Aceptada · **Fecha:** 2026-12-13

## Contexto
Supabase ofrece conexión directa, pooler compartido en modo sesión (5432) y en modo transacción (6543). El modo transacción no admite sentencias preparadas ni estado de sesión (bloqueos de sesión, `LISTEN/NOTIFY`, tablas temporales). `rdd-postgres` usa `sqlx`, que prepara sentencias, y `rdd migrate` usa el historial `_sqlx_migrations` con bloqueo de sesión.

## Decisión
| Uso | Conexión |
|---|---|
| `registry-api` (proceso persistente) | Directa (IPv6, o con el complemento IPv4) o pooler compartido en **modo sesión** si la red es solo IPv4 |
| `rdd migrate` | Directa o modo sesión |
| Funciones serverless o *edge* que abran muchas conexiones cortas | Modo transacción con sentencias preparadas desactivadas |

El modo transacción **no** se usa para el servicio ni para migraciones.

El nombre de usuario cambia según el tipo de conexión (`postgres` en directa; `postgres.[PROJECT-REF]` en el pooler compartido). Se copia siempre desde el botón *Connect* del panel.

## Consecuencias
-   `registry-api` se conecta con un rol propio de mínimo privilegio; las tablas de `registry` tienen RLS activado y sin acceso para `anon` y `authenticated`.
-   Los triggers que serializan escrituras usan bloqueos de transacción (`pg_advisory_xact_lock`), que son compatibles con cualquier modo.
-   Verificar la documentación vigente de Supabase al desplegar: puertos, hosts y soporte de sentencias preparadas pueden cambiar.
