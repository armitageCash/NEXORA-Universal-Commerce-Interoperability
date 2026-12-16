# Demo: Belleza & Spa Luna (NCP)

Ejemplo didáctico de una sola entidad NCP con dos perfiles:

- **PAYABLE**: vende productos de belleza (catálogo/orden/pago).
- **BOOKABLE**: ofrece servicios de SPA (disponibilidad/cotización/retención/reserva).

## Archivos

- `public/.well-known/ncp/manifest.json` — manifiesto NCP de la entidad (ruta estándar, valida contra `schemas/manifest/manifest.schema.json`).
- `server.mjs` — backend Node.js mínimo (sin dependencias) que expone el manifest y endpoints de demo.

## Ejecutar

Requisito: Node.js >= 22.

```bash
node server.mjs
# o
npm run start
```

El servidor inicia en `http://localhost:3000`.

## Probar

```bash
# Manifest NCP (ruta estándar)
curl http://localhost:3000/.well-known/ncp/manifest.json

# Productos (PAYABLE)
curl http://localhost:3000/catalog

# Servicios SPA (BOOKABLE)
curl http://localhost:3000/services

# Crear una retención de cita (BOOKABLE) - demo
curl -X POST http://localhost:3000/booking/hold \
  -H "content-type: application/json" \
  -d '{"offering_id":"ncp:offering:co:belleza-y-spa-luna:facial-hidratante","requested_slot":"2026-12-20T15:00:00-05:00"}'
```

## Nota

Esta demo es **didáctica**: no persiste datos, no procesa pagos reales y las firmas del manifest son placeholders. Muestra cómo una entidad puede declarar capacidades PAYABLE + BOOKABLE en NCP.
