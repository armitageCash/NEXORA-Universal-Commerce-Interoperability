<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0005 — Commerce Lifecycle

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001, NCP-0002 |
| **Origen** | Documento fundacional: §13 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 13. Ciclo de vida comercial

Estados universales propuestos:

-   `CREATED`
-   `REQUESTED`
-   `ACCEPTED`
-   `PENDING`
-   `COMPLETED`
-   `REJECTED`
-   `EXPIRED`
-   `CANCELLED`
-   `REQUIRES_ACTION`
-   `UNDER_REVIEW`
-   `REVERSED`
-   `FAILED`

No todos los estados aplican a todos los perfiles. Cada perfil debe
especificar sus transiciones válidas y sus condiciones.

### 13.1 Autoridad por tipo de estado

  Hecho                         Autoridad
  ----------------------------- -------------------------------------------
  Solicitud de reserva          Consumidor o aplicación
  Reserva aceptada/confirmada   Backend del negocio
  Pago autorizado/capturado     PSP
  Pago liquidado                PSP o entidad financiera
  Servicio completado           Negocio
  Reembolso confirmado          PSP
  Disputa                       Participantes y proveedor correspondiente

### 13.2 Sistemas distribuidos

No se debe exigir una transacción ACID distribuida entre sistemas
independientes. Las operaciones de larga duración deben contemplar:

-   Idempotencia.
-   Reintentos.
-   Expiraciones.
-   Eventos.
-   Compensaciones.
-   Consulta de estado autoritativo.

Ejemplo: si una reserva expira después de una autorización de pago, la
implementación debe ejecutar la acción compensatoria que soporte el PSP,
como anulación o reversión. El protocolo debe representar el resultado
real, no asumir que la compensación siempre es inmediata.
