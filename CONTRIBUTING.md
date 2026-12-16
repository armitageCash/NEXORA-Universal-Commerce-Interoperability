# Contribuir

1.  Cambios al **protocolo**: edite `spec/NEXORA-Universal-Commerce-Interoperability.md` y ejecute `make site` para regenerar `rfcs/` y `docs/`. Una PR que cambie `spec/` sin regenerar falla en CI.
2.  Cambios a la **implementación**: respete la estructura de cuatro capas de `rdd` (`domain`, `application`, `infrastructure`, `presentation`); el dominio no importa HTTP ni SQL.
3.  Cambios a **migraciones**: añada un archivo nuevo en `apps/registry-api/migrations/` (no edite uno aplicado) y pruébelo contra PostgreSQL.
4.  Cambios a **esquemas**: actualice los ejemplos y ejecute `make schemas`.
5.  Antes de abrir la PR: `make lint test`.

Los commits y PR deben referenciar el identificador del requisito o de la RFC afectada.
