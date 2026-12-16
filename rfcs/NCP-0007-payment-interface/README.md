<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0007 — Payment Interface

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0005 |
| **Origen** | Documento fundacional: §15 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 15. Payment Interface

NEXORA no custodia fondos, no procesa tarjetas y no sustituye a un PSP.

El backend del negocio coordina con un proveedor de pagos autorizado. El
PSP mantiene la autoridad sobre los estados financieros.

### 15.1 Payment Intent

Modelo conceptual:

-   `payment_id`
-   `operation_id`
-   `beneficiary`
-   `amount`
-   `currency`
-   `psp`
-   `status`
-   `expires_at`

Los importes deben representarse como cadenas decimales y la moneda debe
utilizar un código reconocido, por ejemplo ISO 4217.

### 15.2 Estados propuestos

-   `CREATED`
-   `REQUIRES_ACTION`
-   `PROCESSING`
-   `FAILED`
-   `AUTHORIZED`
-   `CAPTURED`
-   `SETTLED`
-   `CANCELLED`
-   `EXPIRED`
-   `REFUND_PENDING`
-   `REFUNDED`
-   `DISPUTED`
-   `REVERSED`

Cada adaptador PSP debe declarar los estados y operaciones que soporta.
No se debe asumir que todos los proveedores implementan las mismas
capacidades.

### 15.3 Reglas de seguridad

-   Verificar autenticidad de webhooks.
-   Validar referencia, importe y moneda.
-   Deduplicar eventos.
-   Consultar el estado autoritativo al PSP cuando corresponda.
-   Aplicar idempotencia a cargos, capturas y reembolsos.
-   Rechazar la reutilización de una clave de idempotencia con un
    payload diferente.
-   No confiar únicamente en respuestas del navegador o de un agente IA.
-   No enviar datos de tarjetas ni credenciales privadas a herramientas
    o agentes.
