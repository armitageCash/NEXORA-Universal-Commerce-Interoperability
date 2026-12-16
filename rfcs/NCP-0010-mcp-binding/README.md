<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0010 — MCP Binding

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001, NCP-0006 |
| **Origen** | Documento fundacional: §18 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 18. MCP Binding

MCP es una interfaz para exponer capacidades de NCP a agentes
compatibles. No reemplaza la semántica comercial ni la autoridad del
negocio.

### 18.1 Tools propuestas

-   `nexora.discover`
-   `nexora.entity.describe`
-   `nexora.capabilities.list`
-   `nexora.catalog.search`
-   `nexora.availability.check`
-   `nexora.quote.create`
-   `nexora.booking.request`
-   `nexora.order.request`
-   `nexora.payment.prepare`
-   `nexora.operation.status`
-   `nexora.payment.status`
-   `nexora.operation.cancel`

Los nombres son propuestas de diseño y deben revisarse contra las
convenciones de la versión MCP seleccionada al implementar.

### 18.2 Niveles de riesgo

  -----------------------------------------------------------------------
  Nivel                   Ejemplos                Controles
  ----------------------- ----------------------- -----------------------
  R0                      Descubrimiento          Acceso público limitado

  R1                      Consulta de             Límites y validación
                          disponibilidad          

  R2                      Cotización              Validación de contexto
                                                  y vigencia

  R3                      Solicitud de reserva u  Autorización y
                          orden                   confirmación del
                                                  usuario

  R4                      Captura, cargo o        Autorización reforzada
                          reembolso               y controles explícitos
  -----------------------------------------------------------------------

Un agente puede preparar una operación sin completarla. Las acciones de
mayor impacto requieren autorización explícita y controles acordes al
riesgo. No se deben transmitir credenciales privadas o datos de tarjetas
a MCP.
