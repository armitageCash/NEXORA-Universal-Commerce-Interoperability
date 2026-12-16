<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0002 — Entity & Capability Model

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001 |
| **Origen** | Documento fundacional: §6, §9 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

## 6. Modelo de participantes y conceptos

### 6.1 Entidad (`Entity`)

Participante económico que publica una identidad y capacidades. Puede
representar una empresa, organización o individuo que ofrece bienes o
servicios.

Campos conceptuales:

-   `id`: identificador global estable.
-   `type`: `business`, `individual` u `organization`.
-   `name`: nombre público.
-   `jurisdiction`: jurisdicción principal.
-   `status`: estado de publicación.
-   `locations`: ubicaciones asociadas.
-   `profiles`: perfiles comerciales soportados.
-   `capabilities`: operaciones anunciadas.
-   `offerings`: bienes, servicios o recursos publicados.
-   `trust`: información de verificación.
-   `manifest_uri`: ubicación del manifiesto.

### 6.2 Actor (`Actor`)

Persona, organización o agente autorizado para actuar en nombre propio o
de una entidad. La identidad de la entidad no implica que cualquier
actor pueda operar sobre ella.

### 6.3 Capacidad (`Capability`)

Operación que una entidad declara y puede atender.

Campos conceptuales:

-   `id`
-   `version`
-   `operation`
-   `input_schema`
-   `output_schema`
-   `endpoint`
-   `authorization`
-   `execution_authority`

La autoridad de ejecución de una capacidad comercial debe permanecer en
la entidad que controla el recurso. Una entidad no debe anunciar
operaciones que no puede ejecutar.

### 6.4 Oferta (`Offering`)

Bien, servicio, recurso, producto, tarifa o prestación que una entidad
pone a disposición.

Campos conceptuales:

-   `id`
-   `name`
-   `type`
-   `description`
-   `resource_ids`
-   `price`
-   `availability`

### 6.5 Otros conceptos

-   **Resource:** recurso cuya disponibilidad o uso se administra.
-   **Manifest:** declaración pública de identidad y capacidades.
-   **Registry:** operador que indexa y resuelve entidades.
-   **Gateway:** intermediario opcional de descubrimiento o
    enrutamiento.
-   **Quote:** cotización con precio y condiciones.
-   **Reservation:** solicitud o compromiso de reserva.
-   **Order:** obligación comercial solicitada.
-   **Payment Intent:** intención de pago asociada a una operación.
-   **Fulfillment:** cumplimiento o entrega de una obligación.
-   **Provider:** proveedor externo, por ejemplo un PSP.
-   **Consumer:** persona o sistema que descubre y solicita una
    capacidad.

## 9. Perfiles comerciales

Los perfiles son conjuntos extensibles de capacidades y semánticas
especializadas. No son categorías excluyentes.

### 9.1 Perfiles iniciales

**BOOKABLE**

Para recursos o servicios que requieren consultar disponibilidad y
gestionar reservas:

-   Alojamiento.
-   Movilidad.
-   Alquiler de vehículos.
-   Visitas inmobiliarias.
-   Citas profesionales.
-   Citas médicas.
-   Eventos.
-   Alquiler de equipos.

**PAYABLE**

Para bienes, servicios u obligaciones que pueden cotizarse, ordenarse o
pagarse:

-   Retail.
-   Restaurantes y delivery.
-   Servicios públicos.
-   Suscripciones.
-   Educación.
-   Telecomunicaciones.
-   Facturas.
-   Servicios profesionales.

Ambos perfiles comparten el núcleo de entidades, actores, capacidades,
autorización, operaciones, eventos y pagos.

### 9.2 Perfiles extensibles

-   **TRADEABLE:** bienes físicos o digitales, maquinaria, vehículos,
    activos comerciales y licencias.
-   **DELIVERABLE:** transporte, logística, distribución, delivery y
    servicios en sitio.
-   **CONTRACTABLE:** acuerdos profesionales, alquileres, servicios
    empresariales y contratos comerciales.

Los perfiles futuros deben reutilizar el core y declarar claramente sus
extensiones.
