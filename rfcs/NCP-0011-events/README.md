<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0011 — Events & Webhooks

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001, NCP-0013 |
| **Origen** | Documento fundacional: §19 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 19. Events & Webhooks

Eventos iniciales propuestos:

-   `entity.created`
-   `entity.updated`
-   `manifest.updated`
-   `booking.requested`
-   `booking.accepted`
-   `booking.confirmed`
-   `booking.expired`
-   `booking.cancelled`
-   `order.created`
-   `order.accepted`
-   `order.completed`
-   `payment.created`
-   `payment.authorized`
-   `payment.captured`
-   `payment.failed`
-   `payment.refunded`
-   `fulfillment.started`
-   `fulfillment.completed`
-   `keyset.updated`
-   `key.revoked`

Envelope conceptual:

``` json
{
  "event_id": "event-unique-id",
  "type": "booking.confirmed",
  "version": "0.1.0",
  "source": "ncp:entity:example:business",
  "occurred_at": "2026-12-13T12:00:00Z",
  "operation_id": "operation-unique-id",
  "correlation_id": "correlation-id",
  "expires_at": "2026-12-13T12:05:00Z",
  "data": {},
  "signatures": []
}
```

No debe asumirse entrega exactly-once. Los consumidores deben tolerar
duplicados y eventos fuera de orden. Se requieren firmas (Anexo A.13), reintentos,
dead-letter handling e idempotencia. El orden, cuando sea necesario,
debe definirse por agregado o entidad.
