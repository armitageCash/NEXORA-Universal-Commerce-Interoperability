# ADR-0005 — Fuente de verdad de la especificación y sitio generado

**Estado:** Aceptada · **Fecha:** 2026-12-13

## Contexto
La especificación nació como un documento fundacional único. El proyecto la publica como 13 RFC y como un sitio estático.

## Decisión
-   **Fuente:** `spec/NEXORA-Universal-Commerce-Interoperability.md`.
-   **Vistas derivadas y generadas:** `rfcs/*/README.md` y el sitio de GitHub Pages en `docs/`. Las produce `scripts/build-site.mjs` (Node + pandoc), que reparte las secciones entre RFC y enlaza las referencias cruzadas.
-   **GitHub Pages** sirve la carpeta `docs/` de la rama principal (sin flujo de despliegue).
-   La CI regenera y falla si hay diferencias (`make site-check`).
-   Cuando una RFC se ratifique, su carpeta en `rfcs/` pasa a ser la fuente y se retira del documento fundacional.

## Consecuencias
-   No se edita `docs/` ni `rfcs/` a mano.
-   Las tablas del documento usan sintaxis de pandoc; el sitio es la vista de lectura canónica y GitHub puede no renderizar algunas tablas del archivo fuente.
