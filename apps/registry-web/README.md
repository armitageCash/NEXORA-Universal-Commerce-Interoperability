# registry-web (provisional)

Consola web del Registry: Vue 3 + TanStack **Query** (datos), **Router** (rutas) y **Table** (resultados). La interfaz definitiva se define más adelante; esto es un punto de partida.

```bash
cp .env.example .env     # VITE_REGISTRY_API_URL
pnpm dev:web             # desde la raíz
```

-   Hoy: búsqueda con filtros y ficha de entidad con la evidencia de verificación.
-   Habla únicamente con `registry-api` (nunca con Postgres) mediante `@nexora/registry-client`.
-   Versiones: `@tanstack/vue-table` v8 (la v9 cambia la API; migración pendiente) y `@tanstack/vue-router` 1.x. TypeScript 5.9 mientras `vue-tsc` no declare soporte de TypeScript 7.
-   Pendiente: autenticación, publicación de manifiestos, paginación por cursor, i18n.
