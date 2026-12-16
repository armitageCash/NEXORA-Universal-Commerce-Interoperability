<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0001 — Core Protocol

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | — |
| **Origen** | Documento fundacional: §7, §8, §10, §21 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 7. Identificadores

Las entidades y operaciones necesitan identificadores estables, globales
y no dependientes exclusivamente de un nombre comercial o dominio web.

Ejemplos ilustrativos:

``` text
ncp:entity:co:business:hotel-caribe
ncp:offering:co:hotel-caribe:standard-room
ncp:operation:co:hotel-caribe:reservation-001
```

Estos ejemplos no constituyen todavía un esquema definitivo. Antes de
ratificar el estándar se deben resolver:

-   Prevención de colisiones.
-   Delegación de namespaces.
-   Autoridad de asignación.
-   Migración y renombrado.
-   Revocación y recuperación.
-   Resolución de identificadores.
-   Compatibilidad entre jurisdicciones.

Existe una propuesta de formato, autoridad de asignación, anclaje a
dominio y resolución de colisiones en el Anexo B.4, sujeta a
ratificación.

## 8. Operaciones y semántica común

Una solicitud de operación puede contener:

``` json
{
  "protocol": "ncp",
  "protocol_version": "0.1.0",
  "operation_id": "ncp:operation:example:001",
  "operation_type": "booking.create",
  "entity_id": "ncp:entity:example:business:hotel",
  "actor": {
    "type": "application",
    "id": "example-client"
  },
  "idempotency_key": "unique-request-key",
  "created_at": "2026-12-13T12:00:00Z",
  "payload": {},
  "authorization": {},
  "correlation_id": "correlation-example",
  "expires_at": "2026-12-13T12:05:00Z",
  "signatures": []
}
```

Este ejemplo es ilustrativo; los esquemas normativos deben definir
campos requeridos, formatos, validaciones y extensiones. Las solicitudes
de operación se firman conforme al Anexo A.13; `expires_at` y
`signatures` forman parte de esa regla.

No deben incluirse secretos, credenciales privadas, números completos de
tarjetas ni datos financieros sensibles en el objeto universal.

### 8.1 Intent, Command y Execution

Es fundamental distinguir:

-   **Intent:** expresa lo que desea el consumidor. No es una orden
    ejecutable.
-   **Command:** representa una solicitud estructurada dirigida a una
    capacidad.
-   **Execution:** decisión y ejecución del backend autorizado.

Una intención no equivale a una orden. Una orden solicitada no significa
que haya sido aceptada. Una orden aceptada no significa que esté
completada.

## 10. Catálogo inicial de capacidades

### Discovery

-   `discovery.search`
-   `discovery.describe`
-   `discovery.resolve`

### Catalog

-   `catalog.list`
-   `catalog.get`
-   `catalog.search`

### Availability

-   `availability.check`
-   `availability.calendar`

### Booking

-   `booking.hold`
-   `booking.create`
-   `booking.confirm`
-   `booking.modify`
-   `booking.cancel`
-   `booking.status`

### Commerce

-   `quote.create`
-   `quote.get`
-   `order.create`
-   `order.get`
-   `order.cancel`

### Payments

-   `payment.prepare`
-   `payment.authorize`
-   `payment.capture`
-   `payment.status`
-   `payment.refund`

### Fulfillment

-   `fulfillment.create`
-   `fulfillment.track`
-   `fulfillment.confirm`

### Trust

-   `identity.verify`
-   `credential.verify`
-   `operation.verify`
-   `manifest.verify` (ver Anexo A.10.3)

Una entidad solo debe publicar las capacidades que realmente soporta. La
declaración de una capacidad no sustituye la autorización ni garantiza
que una operación concreta vaya a ser aceptada.

## 21. Estándares y tecnologías relacionadas

NCP debe reutilizar estándares existentes cuando sean adecuados, en
lugar de reinventarlos.

Candidatos a evaluar y fijar por versión en los RFC:

-   OpenAPI para descripción de APIs.
-   JSON Schema 2020-12 para validación de estructuras.
-   MCP para integración con herramientas y agentes.
-   A2A como mecanismo opcional de cooperación entre agentes.
-   OAuth 2.0 / OpenID Connect para autenticación y autorización según
    perfiles.
-   W3C Verifiable Credentials 2.0 para credenciales verificables.
-   JWS (RFC 7515) y JWK (RFC 7517) como envelope y formato de claves de
    firma.
-   JSON Canonicalization Scheme, JCS (RFC 8785) e I-JSON (RFC 7493) para
    la forma canónica de los objetos firmados.
-   NIST FIPS 204 (ML-DSA) y FIPS 205 (SLH-DSA) para firmas
    post-cuánticas, con su serialización JOSE/COSE (RFC 9964); FIPS 206
    (FN-DSA) solo cuando sea final.
-   Algoritmos compuestos PQ/clásicos
    (`draft-ietf-jose-pq-composite-sigs`) como opción experimental.
-   ISO 4217 para monedas.
-   IANA Time Zone Database para zonas horarias.
-   BCP 47 para etiquetas de idioma.

Antes de congelar cada RFC se deben verificar las versiones estables y
sus perfiles de interoperabilidad. No se deben tratar borradores o
versiones preliminares como dependencias definitivas.
