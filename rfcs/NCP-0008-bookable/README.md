<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0008 — Bookable Profile

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0002, NCP-0005 |
| **Origen** | Documento fundacional: §16 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 16. Perfil BOOKABLE

BOOKABLE cubre recursos o servicios que requieren disponibilidad,
cotización, retención o reserva.

### 16.1 Recursos

Ejemplos:

-   Habitaciones.
-   Vehículos.
-   Inmuebles para visitas.
-   Conductores.
-   Citas profesionales.
-   Citas médicas.
-   Asientos para eventos.
-   Equipos en alquiler.

### 16.2 Operaciones

-   `availability.check`
-   `availability.search`
-   `booking.quote`
-   `booking.hold`
-   `booking.create`
-   `booking.confirm`
-   `booking.modify`
-   `booking.cancel`
-   `booking.status`

### 16.3 Disponibilidad

La respuesta de disponibilidad debe identificar recurso, intervalo,
cantidad, disponibilidad y referencia de precio cuando aplique.

La disponibilidad es informativa hasta que el backend del negocio acepte
una retención o reserva.

### 16.4 Hold

Una retención puede incluir:

-   ID de retención.
-   Recurso.
-   Intervalo.
-   Fecha de expiración.
-   Precio y condiciones.
-   Política de cancelación.
-   Entidad responsable.

El backend del negocio controla la retención y su expiración.

La confirmación solo puede proceder del backend de la entidad. Si
requiere pago, debe vincularse a un estado verificado del PSP según las
reglas de la entidad.
