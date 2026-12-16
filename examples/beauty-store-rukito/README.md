# Demo: Belleza & Spa Luna (NCP) — versión Rukito/rdd

Versión de la demo didáctica usando [Rukito (rdd)](https://jhonwick20262027-boop.github.io/rukito/index.html), el framework Rust DDD del ecosistema.

Misma entidad de ejemplo que `examples/beauty-store-spa/`:

- **PAYABLE**: productos de belleza (catálogo).
- **BOOKABLE**: servicios de SPA (reserva/hold).

## Archivos clave

- `public/.well-known/ncp/manifest.json` — manifiesto NCP (ruta estándar, misma fuente que la demo Node).
- `src/app_controller.rs` — controller Rukito con endpoints de demo.
- `src/main.rs` — arranque de la app (modo in-memory, sin DB).

## Ejecutar

Requisitos: Rust + toolchain configurada (GNU con MinGW o MSVC con C++ Build Tools) y acceso a la dependencia `rdd-framework`.

```bash
cd examples/beauty-store-rukito
cargo run
```

El servidor inicia en `http://localhost:3000` (configurable por `HOST`/`PORT`).

## Probar

```bash
curl http://localhost:3000/.well-known/ncp/manifest.json
curl http://localhost:3000/catalog
curl http://localhost:3000/services
curl -X POST http://localhost:3000/booking/hold \
  -H "content-type: application/json" \
  -d '{"offering_id":"ncp:offering:co:belleza-y-spa-luna:facial-hidratante","requested_slot":"2026-12-20T15:00:00-05:00"}'
```

## Nota

Demo **didáctica**: no persiste datos, no procesa pagos reales y las firmas del manifest son placeholders. La lógica de negocio real vive en el backend de la entidad; Rukito aquí solo expone la superficie NCP de ejemplo.
