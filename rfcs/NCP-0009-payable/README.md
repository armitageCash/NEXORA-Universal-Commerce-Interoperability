<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0009 — Payable Profile

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0002, NCP-0005, NCP-0007 |
| **Origen** | Documento fundacional: §17 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 17. Perfil PAYABLE

PAYABLE cubre bienes, servicios u obligaciones que pueden cotizarse,
ordenarse o pagarse.

### 17.1 Casos de uso

-   Retail.
-   Restaurantes.
-   Delivery.
-   Servicios públicos.
-   Telecomunicaciones.
-   Suscripciones.
-   Educación.
-   Facturas.
-   Servicios profesionales.

### 17.2 Operaciones

-   `catalog.search`
-   `catalog.get`
-   `quote.create`
-   `order.create`
-   `order.status`
-   `invoice.get`
-   `payment.prepare`
-   `payment.status`
-   `payment.refund`

### 17.3 Conceptos diferenciados

-   **Purchase:** compra de un bien o servicio.
-   **Invoice:** documento de cobro emitido.
-   **Bill:** obligación pendiente de pago.
-   **Subscription:** relación de cobro recurrente.
-   **Service Charge:** cargo por un servicio.

Un `Bill` puede incluir emisor, referencia protegida del cliente,
importe pendiente, moneda, vencimiento, estado y métodos de pago.

Las referencias de clientes y las obligaciones privadas no deben
publicarse en discovery.
