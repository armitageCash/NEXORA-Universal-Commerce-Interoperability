# ADR-0003 — Un registro por base de datos

**Estado:** Aceptada · **Fecha:** 2026-12-13

## Contexto
El Registry puede ser público, privado, híbrido o regional (Anexo B.2). Se podría modelar multi-tenancy dentro de una misma base.

## Decisión
**Una instancia = un registro = una base de datos.** La tabla `registry.instance` tiene una sola fila con la configuración (visibilidad, política de confianza, perfiles aceptados).

## Consecuencias
-   Un registro privado se despliega como una instancia más, en su propio proyecto Supabase o su propio Postgres, sin riesgo de fuga entre inquilinos.
-   La federación entre registros usa la Federation API (Anexo B.8), no consultas entre bases.
-   Operar muchos registros pequeños es responsabilidad del operador. Si más adelante se necesita multi-tenancy, se tratará como una RFC aparte.
