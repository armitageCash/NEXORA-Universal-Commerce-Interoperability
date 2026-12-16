# NEXORA --- Universal Commerce Interoperability

> **Tagline:** Commerce without borders.\
> **Descriptor:** The Open Infrastructure for Global Commerce\
> **Principle:** One protocol. Every business. Every market.

**Documento:** Visión, arquitectura y especificación fundacional\
**Protocolo:** NCP --- Nexora Commerce Protocol\
**Versión:** 0.1.0\
**Estado:** Draft / Experimental\
**Revisión:** r3 (2026-12-13) — añade firmas pre y post cuánticas (NCP-0013, Anexo A), Registry y federación (NCP-0004, Anexo B) y monorepo de referencia (sección 28)\
**Alcance:** Global, con despliegue inicial previsto en Colombia\
**Representación:** JSON (canónica) y YAML (alternativa de autoría)\
**Interfaces iniciales:** HTTP/JSON y MCP

------------------------------------------------------------------------

## 1. Resumen ejecutivo

NEXORA es una infraestructura abierta de interoperabilidad comercial.
Permite que negocios, organizaciones y otros participantes económicos
publiquen sus entidades y capacidades mediante manifiestos legibles por
máquinas, sean descubiertos a través de registros federados y reciban
solicitudes comerciales desde aplicaciones, plataformas y agentes de
inteligencia artificial.

NEXORA no pretende ser un marketplace, PSP, ERP, CRM, OTA, superapp ni
agente de IA. Su función es definir un lenguaje común y mecanismos
interoperables para descubrir capacidades y solicitar operaciones
comerciales entre sistemas independientes.

El protocolo no se apropia de la identidad, los datos, la ejecución ni
el dinero de los participantes:

-   Cada entidad conserva el control de su backend y de la ejecución de
    sus operaciones.
-   Cada proveedor de pagos conserva la autoridad sobre autorización,
    captura, liquidación y reembolso.
-   Los registros federados facilitan descubrimiento; no confirman
    disponibilidad ni ejecutan transacciones.
-   Las aplicaciones y agentes actúan dentro de los permisos otorgados
    por los participantes.

La especificación es abierta y agnóstica respecto al lenguaje, base de
datos, hosting, proveedor de pagos y gateway utilizado.

## 2. Principios fundacionales

1.  **Abierto:** cualquier participante puede implementar el protocolo
    sin solicitar permiso ni pagar regalías por el uso de la
    especificación.
2.  **Interoperable:** una aplicación puede descubrir e interactuar con
    entidades sin desarrollar una integración privada para cada negocio.
3.  **Federado:** múltiples operadores pueden mantener registros
    independientes e intercambiar referencias.
4.  **Autoridad distribuida:** cada participante mantiene la autoridad
    sobre los recursos y operaciones que controla.
5.  **Neutralidad tecnológica:** no se impone lenguaje, infraestructura,
    base de datos, proveedor de pagos ni modelo de despliegue.
6.  **Seguridad por diseño:** identidad, autorización, idempotencia,
    procedencia y verificación son parte del protocolo.
7.  **Extensible:** los perfiles comerciales y jurisdiccionales pueden
    evolucionar sin romper el núcleo.
8.  **Global desde el diseño:** el núcleo no codifica reglas exclusivas
    de Colombia; las particularidades se expresan mediante perfiles
    jurisdiccionales.
9.  **Privacidad:** los manifiestos publican capacidades comerciales, no
    secretos ni datos personales de clientes.
10. **Separación de responsabilidades:** descubrimiento, intención,
    solicitud, ejecución y liquidación son conceptos distintos.

La apertura de la especificación no significa que los datos privados,
credenciales, operaciones o transacciones sean públicos.

## 3. Qué es y qué no es NEXORA

### 3.1 Es

-   Una especificación abierta de interoperabilidad comercial.
-   Un modelo común de entidades, capacidades y operaciones.
-   Un formato de manifiesto machine-readable.
-   Un mecanismo de descubrimiento federado.
-   Un conjunto de interfaces para conectar aplicaciones y agentes.
-   Un conjunto de pruebas de conformidad y componentes de referencia.

### 3.2 No es

-   Un marketplace centralizado.
-   Un procesador o custodio de pagos.
-   Un ERP o CRM.
-   Un proveedor obligatorio de identidad.
-   Un motor que decide por los negocios.
-   Un sistema central que almacena todas las operaciones comerciales.
-   Un sustituto de las leyes, licencias o regulaciones de cada
    jurisdicción.

## 4. Decisiones arquitectónicas confirmadas

Estas decisiones constituyen la base del diseño de NCP 0.1.0:

  -----------------------------------------------------------------------
  Área                                Decisión
  ----------------------------------- -----------------------------------
  Publicación                         Abierta, con niveles diferenciados
                                      de confianza

  Descubrimiento                      Federación de registros
                                      independientes

  Ejecución                           El backend de la entidad conserva
                                      la autoridad final

  Pagos                               El PSP controla los estados
                                      financieros autoritativos

  Perfiles iniciales                  BOOKABLE y PAYABLE

  Núcleo                              Compartido, extensible y agnóstico

  Despliegue                          Centralizado, federado o
                                      self-hosted según implementación

  Transporte                          HTTP/JSON y bindings adicionales
                                      como MCP
  -----------------------------------------------------------------------

Los registros pueden indexar información, pero no pueden modificar las
capacidades de una entidad, confirmar reservas, autorizar pagos ni
sustituir el backend de negocio.

## 5. Arquitectura lógica

NCP separa la semántica comercial de los mecanismos de transporte.

``` text
┌──────────────────────────────────────────────────────────┐
│                    EXPERIENCE LAYER                       │
│ Web · Mobile · Enterprise Apps · AI Agents · Assistants   │
├──────────────────────────────────────────────────────────┤
│                   CONNECTIVITY LAYER                      │
│ HTTP/JSON · MCP · A2A · SDKs · Webhooks                   │
├──────────────────────────────────────────────────────────┤
│                  COMMERCE PROTOCOL                        │
│ Entity · Capability · Catalog · Quote · Booking · Order  │
│ Payment Intent · Fulfillment · Events                     │
├──────────────────────────────────────────────────────────┤
│                 TRUST & FEDERATION                        │
│ Identity · Authorization · Credentials · Discovery       │
│ Registries · Provenance · Routing                         │
├──────────────────────────────────────────────────────────┤
│                  INFRASTRUCTURE                            │
│ Business Backends · Databases · PSPs · Regional Nodes     │
│ Cloud · On-premise · Self-hosted                           │
└──────────────────────────────────────────────────────────┘
```

REST, MCP y A2A son interfaces o bindings. No definen por sí mismos el
significado de una reserva, orden o pago.

### 5.1 Componentes del ecosistema

-   **NCP --- Nexora Commerce Protocol:** especificación universal de
    operaciones comerciales.
-   **NCP Manifest:** declaración machine-readable de una entidad y sus
    capacidades.
-   **Nexora Registry:** registro independiente de entidades y
    manifiestos.
-   **Federation Layer:** intercambio de referencias y metadatos entre
    registros.
-   **Global Gateway:** componente opcional para descubrimiento,
    resolución y enrutamiento.
-   **Nexora MCP:** binding para exponer capacidades a agentes
    compatibles con MCP.
-   **Payment Interface:** contrato común para integrar PSP
    independientes.
-   **SDK:** librerías para facilitar implementaciones.
-   **Signer/Verifier:** componentes de referencia para canonicalización,
    emisión y verificación de firmas (Anexo A).
-   **Conformance Suite:** pruebas automatizadas de compatibilidad.

Ningún componente de referencia es obligatorio para implementar el
protocolo.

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

## 11. NCP Manifest

El manifiesto es la declaración machine-readable que permite describir
una entidad y sus capacidades.

### 11.1 Formato

-   JSON es la representación canónica para intercambio.
-   YAML puede utilizarse como formato alternativo de autoría.
-   La versión del manifiesto debe ser independiente de la versión del
    protocolo.
-   El manifiesto debe poder validarse mediante JSON Schema.
-   Debe soportar firmas digitales verificables, emitidas y verificadas
    según el Anexo A (NCP-0013).
-   La firma se calcula sobre la forma canónica JSON (JCS, RFC 8785) del
    manifiesto sin el miembro `signatures`. Los bytes de un archivo YAML
    nunca se firman: el YAML se convierte a JSON con el perfil
    `NCP-YAML-1` (Anexo A.4.2).
-   Soporta algoritmos pre-cuánticos (por ejemplo, Ed25519),
    post-cuánticos (ML-DSA, SLH-DSA) y combinaciones híbridas, con
    agilidad criptográfica y una política de firma declarada en el propio
    manifiesto.

### 11.2 Ubicación directa

Se propone el siguiente patrón:

``` text
https://business.example/.well-known/ncp/manifest.json
```

Una entidad también puede publicar su manifiesto en uno o varios
registros federados.

### 11.3 Estructura propuesta

``` json
{
  "protocol": {
    "name": "ncp",
    "version": "0.1.0"
  },
  "manifest": {
    "version": "0.1.0",
    "sequence": 1,
    "updated_at": "2026-12-13T12:00:00Z",
    "expires_at": "2027-03-13T12:00:00Z"
  },
  "identity": {
    "id": "ncp:entity:co:business:example",
    "type": "business",
    "name": "Example Business",
    "jurisdiction": "CO"
  },
  "business": {
    "description": "Example commercial entity"
  },
  "profiles": ["BOOKABLE", "PAYABLE"],
  "capabilities": [],
  "offerings": [],
  "localization": {
    "languages": ["es-CO"],
    "currencies": ["COP"]
  },
  "payment_methods": [],
  "policies": {},
  "trust": {
    "signature_policy": {
      "profile": "SIG-H1",
      "mode": "all",
      "required_algs": ["Ed25519", "ML-DSA-65"],
      "min_pq": 1,
      "keyset_uri": "https://business.example/.well-known/ncp/keys.json"
    }
  },
  "signatures": [
    { "protected": "<base64url>", "signature": "<base64url, Ed25519>" },
    { "protected": "<base64url>", "signature": "<base64url, ML-DSA-65>" }
  ]
}
```

### 11.4 Reglas de publicación

El manifiesto no debe contener:

-   Contraseñas.
-   API keys.
-   Tokens privados.
-   Secretos de PSP.
-   Datos personales de clientes.
-   Referencias privadas de facturas o cuentas.
-   Información que permita ejecutar operaciones sin autorización.

El manifiesto debe describir capacidades, no exponer credenciales. La
firma y procedencia deben poder verificarse. La implementación debe
comprobar que las capacidades declaradas corresponden a operaciones
reales.

Las claves públicas de firma se publican en el NCP Key Set (Anexo A.8) y
nunca se embeben en la firma. Una clave privada jamás forma parte de un
manifiesto.

## 12. Descubrimiento federado

NEXORA utiliza registros independientes que pueden intercambiar
referencias a entidades y manifiestos.

Cada operador puede:

-   Indexar entidades y capacidades.
-   Validar estructura y firma (Anexo A.10).
-   Registrar procedencia y marcas de tiempo.
-   Consultar evidencias de confianza.
-   Publicar resultados de búsqueda.
-   Propagar actualizaciones y revocaciones.

Un registro no puede:

-   Confirmar disponibilidad real.
-   Crear o confirmar reservas en nombre del negocio.
-   Autorizar o capturar pagos.
-   Alterar capacidades declaradas.
-   Sustituir la autoridad del backend de la entidad.

### 12.1 Consistencia

El descubrimiento puede ser eventualmente consistente. La
disponibilidad, autorización y ejecución deben consultarse con la
autoridad correspondiente en el momento de operar.

Un resultado de búsqueda no garantiza disponibilidad, precio final,
autorización ni aceptación.

### 12.2 Confianza entre registros

No debe existir confianza automática entre registros. Cada
implementación debe declarar su política de confianza, fuentes,
procedencia y tratamiento de registros externos.

### 12.3 Firmas, claves y procedencia

Los registros validan las firmas de manifiestos y key sets conforme al
Anexo A.10, conservan el resultado de verificación y lo propagan como
metadato, no como verdad autoritativa. Un registro no puede firmar en
nombre de una entidad; puede emitir atestaciones propias (Anexo A.12) que
dejan constancia de qué verificó y cuándo. Una referencia recibida de
otro registro debe verificarse localmente o tratarse como no verificada
(sección 12.2). Los registros conservan el estado PQC *sticky* (Anexo
A.11) y propagan las revocaciones de claves.

### 12.4 Registry de referencia

El diseño del Registry (público, privado, híbrido y regional), su modelo
de datos, sus APIs, el ciclo de vida de las entradas y el protocolo de
federación se especifican en el Anexo B (NCP-0004).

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

## 14. Trust & Identity

La confianza debe separar verificación de identidad, autorización y
reputación.

### 14.1 Niveles propuestos

  -----------------------------------------------------------------------
  Nivel                               Descripción
  ----------------------------------- -----------------------------------
  T0 --- Unverified                   Publicación sin verificación

  T1 --- Domain Verified              Control del dominio o endpoint

  T2 --- Identity Verified            Titular verificado

  T3 --- Business Verified            Identidad empresarial o
                                      acreditaciones verificadas

  T4 --- Enhanced Assurance           Controles adicionales por industria
                                      o jurisdicción
  -----------------------------------------------------------------------

Estos niveles son una propuesta conceptual y necesitan criterios
verificables antes de convertirse en requisitos normativos.

Cada nivel se asocia a un perfil mínimo de firma (Anexo A.7). Como
orientación, T0–T1 admiten un perfil clásico, T2–T3 apuntan a un perfil
híbrido y T4 a un perfil de alta garantía. Esta asignación es una
propuesta; su exigibilidad se gradúa según la transición de A.14.

### 14.2 Trust Profile

Puede incluir:

-   Estado de verificación.
-   Emisor de la verificación.
-   Tipo de evidencia.
-   Fecha de emisión.
-   Fecha de expiración.
-   Estado de revocación.
-   Alcance de la verificación.
-   Perfil de firma soportado y claves vinculadas (Anexo A.7 y A.8).

No debe exponer información sensible que no sea necesaria para comprobar
la afirmación.

### 14.3 Autorización

La autorización debe considerar:

-   Actor.
-   Entidad.
-   Capacidad.
-   Alcance.
-   Vigencia.
-   Consentimiento.
-   Límites de operación.
-   Contexto de riesgo.

Una entidad verificada no implica que cualquier actor pueda operar en su
nombre.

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

## 20. Cross-border Commerce

El núcleo debe ser internacional desde el diseño. Las diferencias
legales y operativas deben expresarse en perfiles jurisdiccionales
extensibles.

### 20.1 Datos relevantes

-   Jurisdicción.
-   Moneda.
-   Rol de moneda en la operación.
-   Impuestos.
-   Referencia de conversión.
-   Moneda de liquidación.
-   Idioma.
-   Zona horaria.
-   Restricciones comerciales.

Se recomienda reutilizar ISO 4217 para monedas, IANA Time Zone Database
para zonas horarias y BCP 47 para idiomas.

### 20.2 Perfiles jurisdiccionales

Se proponen inicialmente:

-   `NCP-JUR-CO`
-   `NCP-JUR-US`
-   `NCP-JUR-EU`
-   `NCP-JUR-MX`
-   `NCP-JUR-BR`

Estos perfiles deberán definir, según corresponda, identidad, impuestos,
facturación, privacidad, pagos, protección al consumidor, contratos y
restricciones sectoriales.

El núcleo no debe codificar la legislación colombiana como regla global.
Tampoco debe asumir que cualquier combinación de moneda, PSP o
jurisdicción está legalmente disponible.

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

## 22. Seguridad y amenazas

Amenazas iniciales y controles:

  -----------------------------------------------------------------------
  Amenaza                             Control propuesto
  ----------------------------------- -----------------------------------
  Negocios falsos                     Niveles de verificación y
                                      evidencias

  Manifiesto manipulado               Firmas, procedencia y validación

  Endpoint malicioso                  Validación de destino y protección
                                      SSRF

  Solicitudes duplicadas              Idempotencia

  Pagos falsificados                  Verificación con PSP

  Agentes con permisos excesivos      Scopes, consentimiento y límites

  Abuso de APIs                       Rate limits y controles de abuso

  Eventos falsos                      Firmas y autenticación de webhooks

  Datos sensibles expuestos           Minimización y separación de datos
                                      privados
  Falsificación cuántica de firmas    Perfiles híbridos o PQC, anclas con
                                      SLH-DSA y renovación de evidencia
  Downgrade o stripping de firmas     Política firmada, allowlist del
                                      verificador y estado PQC sticky
  Rollback de manifiesto              Secuencia monótona y expiración
  Claves embebidas en la firma        Prohibidas; key set firmado
  -----------------------------------------------------------------------

El modelo de amenaza cuántico para firmas y los controles contra
downgrade se detallan en el Anexo A.3 y A.11.

Los gateways que consulten endpoints externos deben implementar defensas
contra SSRF. No deben permitir que un manifiesto fuerce solicitudes a
localhost, redes privadas, metadata endpoints o servicios internos. La
política de resolución DNS, redirecciones y rangos IP debe formar parte
del diseño de seguridad.

## 23. Conformidad

La conformidad técnica debe distinguirse de la certificación legal,
financiera o sectorial.

Niveles propuestos:

-   **C0 --- Manifest Compatible:** manifiesto válido y verificable
    (incluye canonicalización JCS y verificación de firmas, Anexo A.16).
-   **C1 --- Commerce Compatible:** operaciones comerciales básicas
    compatibles.
-   **C2 --- Commerce Verified:** seguridad, interoperabilidad y estados
    verificados.

Perfiles de conformidad:

-   `C2-BOOKABLE`
-   `C2-PAYABLE`
-   `C2-CROSSBORDER`
-   `C2-PQSIG` (firmas híbridas y post-cuánticas, Anexo A.16)
-   `C2-REGISTRY` (registro y federación, Anexo B.15)

La suite debe probar tanto casos exitosos como errores, reintentos,
expiraciones, autorizaciones, revocaciones y pagos.

### 23.1 Prueba fundamental de interoperabilidad

Implementaciones independientes:

-   Implementación A: Node.js y PostgreSQL.
-   Implementación B: Rust y MongoDB.

Ambas deben publicar manifiestos compatibles y exponer la misma
semántica NCP. Una aplicación cliente debe poder descubrirlas y
solicitar operaciones sin integraciones particulares para cada backend.

El objetivo no es que ambas usen el mismo stack, sino que se comporten
de forma interoperable bajo los mismos contratos.

## 24. Gobernanza abierta

La gobernanza debe evitar que una sola empresa controle unilateralmente
el estándar.

### 24.1 Estructura institucional propuesta

-   **NEXORA Foundation:** eventual organización independiente sin ánimo
    de lucro.
-   **Specification Council:** RFC, versiones y compatibilidad.
-   **Security Council:** identidad, autorización y seguridad.
-   **Developer Community:** SDK y herramientas.
-   **Interoperability Council:** pruebas y conformidad.
-   **Independent Operators:** gateways, registries, PSPs, business
    nodes y aplicaciones.

No se recomienda crear una entidad jurídica costosa al inicio. Primero
se debe publicar la especificación, el repositorio y un proceso abierto
de gobernanza. La constitución jurídica y la jurisdicción deben
evaluarse cuando exista comunidad y recursos suficientes.

### 24.2 Proceso abierto

-   RFC públicas.
-   Propuestas de cambio documentadas.
-   Revisiones técnicas públicas.
-   Historial de decisiones.
-   Registro de conflictos de interés.
-   Versionado semántico.
-   Política de seguridad y divulgación responsable.
-   Proceso público para reportar incompatibilidades.

### 24.3 Licencias propuestas

Pendientes de validación legal:

-   Especificación y documentación: **CC BY 4.0**.
-   SDK, gateway de referencia, MCP server, conformance suite y JSON
    Schemas: **Apache 2.0**.
-   Marca NEXORA y marcas de conformidad: política independiente.

La especificación abierta no implica que cualquier implementación pueda
presentarse como certificada oficialmente. El uso de marca y las
afirmaciones de conformidad deben tener reglas claras.

La disponibilidad de nombre, marca y dominios debe verificarse en los
mercados relevantes antes de comprometerse con la identidad definitiva.

## 25. Stack de referencia

El stack de referencia facilita una primera implementación, pero no es
obligatorio.

  Componente     Opción de referencia
  -------------- -------------------------------------
  Core Gateway   Rust
  SDK            TypeScript y Python; Rust opcional
  Contracts      JSON Schema
  Manifest       JSON / YAML
  API            HTTP / JSON
  MCP Server     TypeScript
  Registry       rdd (Rust) + PostgreSQL (Supabase)
  Registry UI    Vue 3 + TanStack (provisional)
  Search         PostgreSQL más índice especializado
  Events         Webhooks
  Identity       OAuth / OIDC
  Credentials    W3C Verifiable Credentials
  Signatures     JWS + JCS; Ed25519 + ML-DSA-65 (híbrido)
  Payments       Adaptadores PSP
  Testing        Conformance Suite

No se requiere P2P ni consenso distribuido para la primera versión. La
federación de registros independientes es suficiente para comenzar. P2P
podría incorporarse más adelante como mecanismo opcional de transporte o
distribución.

## 26. Roadmap

### Fase 1 --- Protocol Foundation

-   NCP-0001 Core Protocol.
-   NCP-0002 Entity & Capability Model.
-   NCP-0003 Manifest Specification.
-   NCP-0013 Signatures & Cryptographic Agility (borrador, Anexo A).
-   JSON Schemas iniciales.
-   Gobernanza y repositorio público.

### Fase 2 --- Commerce Interoperability

-   Perfiles BOOKABLE y PAYABLE.
-   Commerce Lifecycle.
-   SDK inicial.
-   Business Adapter de referencia.
-   Pruebas entre implementaciones.

### Fase 3 --- Global Discovery

-   Registries independientes (Anexo B).
-   Federación.
-   Trust Profile.
-   Manifiestos firmados (clásicos, híbridos y PQC).
-   Discovery API.

### Fase 4 --- Commercial Execution

-   Payment Interface.
-   MCP Binding.
-   Events & Webhooks.
-   Conformance Suite.

### Fase 5 --- Internationalization

-   Perfil inicial Colombia.
-   Perfiles México, Estados Unidos, Unión Europea y Brasil.
-   Reglas jurisdiccionales extensibles.
-   Pruebas cross-border.

## 27. Criterios de salida para NCP 0.1.0 implementable

La versión experimental debe demostrar:

1.  Manifiestos BOOKABLE y PAYABLE válidos.
2.  Dos registros independientes.
3.  Descubrimiento entre registros.
4.  Verificación de firmas: manifiestos firmados con Ed25519 y con perfil
    híbrido Ed25519 + ML-DSA-65, verificados por al menos dos stacks
    distintos, incluyendo casos de manipulación, downgrade y rollback.
5.  Consulta de disponibilidad.
6.  Solicitud de reserva.
7.  Creación de una obligación o intención de pago.
8.  Confirmación simulada de PSP en entorno de pruebas.
9.  Confirmación comercial por parte del negocio.
10. Reintentos e idempotencia.
11. Manejo de expiraciones.
12. Rechazo de operaciones no autorizadas.
13. Pruebas de eventos duplicados y fuera de orden.
14. Interoperabilidad entre al menos dos stacks distintos.

El primer logro técnico debe ser que un desarrollador pueda levantar un
backend en cualquier lenguaje, publicar un manifiesto y permitir que una
aplicación desconocida descubra sus capacidades sin una integración
particular.

## 28. Estructura del repositorio (monorepo)

El repositorio es un monorepo con un workspace de Cargo (Rust) y uno de
pnpm (TypeScript). El backend usa el framework `rdd`; la base de datos
es PostgreSQL gestionado por Supabase; el frontend del Registry (Vue 3
con TanStack) se define más adelante y su primera versión es provisional.

``` text
nexora/
├── README.md
├── Cargo.toml                 # workspace Rust
├── package.json               # workspace pnpm
├── pnpm-workspace.yaml
├── Makefile
├── LICENSES/
├── CONTRIBUTING.md  CODE_OF_CONDUCT.md  SECURITY.md
├── spec/                      # documento fundacional (fuente de las RFC)
├── rfcs/                      # NCP-0000 … NCP-0013 (vista derivada)
├── adr/                       # decisiones de arquitectura del repositorio
├── docs/                      # sitio de GitHub Pages (generado)
├── schemas/                   # JSON Schemas normativos
├── conformance/               # vectores y pruebas de conformidad
├── examples/                  # manifiestos y key sets de ejemplo
├── governance/
├── apps/
│   ├── registry-api/          # backend: rdd (Rust), DDD en cuatro capas
│   └── registry-web/          # frontend: Vue 3 + TanStack (provisional)
├── crates/                    # librerías Rust compartidas
│   ├── ncp-core/  ncp-canon/  ncp-sign/  ncp-verify/  ncp-cli/
├── packages/                  # librerías TypeScript compartidas
│   ├── ncp-schemas/  ncp-sdk-ts/  registry-client/
├── supabase/                  # configuración y datos de semilla (sin migraciones)
├── infra/                     # Docker y variables de entorno
├── scripts/                   # init, build del sitio, utilidades
└── .github/workflows/
```

Las migraciones SQL viven solo en `apps/registry-api/migrations/` y se
aplican con `rdd migrate`. El directorio `supabase/` no contiene
migraciones, para evitar dos fuentes de verdad.

## 29. Orden recomendado de implementación

No comenzar por el MCP Server ni por un Payment Gateway completo. El
orden recomendado es:

1.  NCP JSON Schemas.
2.  NCP Manifest Validator, incluida la canonicalización JCS y la
    verificación de firmas (Anexo A).
3.  Entity Registry.
4.  Discovery API.
5.  Perfiles BOOKABLE y PAYABLE.
6.  Commerce Lifecycle.
7.  MCP Binding.
8.  Payment Interface.
9.  Federation y Conformance Suite ampliadas.

Este orden prioriza el núcleo interoperable antes de añadir
integraciones de ejecución.

## 30. Paquete de RFC propuesto

  RFC        Título
  ---------- ---------------------------
  NCP-0001   Core Protocol
  NCP-0002   Entity & Capability Model
  NCP-0003   Manifest Specification
  NCP-0004   Registry & Federated Discovery
  NCP-0005   Commerce Lifecycle
  NCP-0006   Trust & Identity
  NCP-0007   Payment Interface
  NCP-0008   Bookable Profile
  NCP-0009   Payable Profile
  NCP-0010   MCP Binding
  NCP-0011   Events & Webhooks
  NCP-0012   Cross-border Commerce
  NCP-0013   Signatures & Cryptographic Agility

## 31. Estado y asuntos pendientes

Este documento consolida la visión y las decisiones arquitectónicas
iniciales. **No es todavía un estándar ratificado ni una especificación
lista para producción.**

Antes de declarar estable NCP 0.1.0 se deben completar, como mínimo:

-   Esquemas normativos completos con validaciones.
-   Semántica exacta de cada operación y transición de estado.
-   Modelo definitivo de identificadores.
-   Formato de firma y rotación de claves (borrador en el Anexo A; falta
    ratificación).
-   Registro final de algoritmos PQC, perfiles `SIG-*` y calendario de
    transición (Anexo A.14 y A.18).
-   Modelo de autorización y delegación.
-   Reglas de federación, revocación y procedencia.
-   Contratos HTTP y errores normalizados.
-   Perfiles de seguridad para MCP.
-   Mapeo de estados por PSP.
-   Perfiles jurisdiccionales y revisión legal.
-   Pruebas de interoperabilidad independientes.

La prioridad es mantener el protocolo pequeño, claro y verificable. Las
extensiones deben añadirse cuando exista un caso interoperable concreto
y no por anticipar todas las necesidades de cada industria.

## Anexo A — Firmas digitales y agilidad criptográfica (NCP-0013)

**Estado:** Draft / Experimental. Este anexo es el contenido inicial de la RFC `NCP-0013 Signatures & Cryptographic Agility`. Las palabras MUST, SHOULD y MAY se usan en el sentido de RFC 2119 / RFC 8174; en este borrador se escriben en mayúsculas solo en las reglas que se pretenden normativas.

### A.1 Alcance y objetivos

Este anexo define cómo se **emiten** y **verifican** firmas digitales sobre objetos NCP representados en JSON (canónico) o YAML (autoría), con soporte para algoritmos **pre-cuánticos** (clásicos), **post-cuánticos** (PQC) e **híbridos**.

Objetivos:

1.  Una sola forma de firmar y verificar para todos los artefactos NCP (manifiestos, key sets, solicitudes de operación, eventos, atestaciones de registro).
2.  **Agilidad criptográfica:** cambiar de algoritmo sin cambiar el protocolo ni los esquemas.
3.  Migración gradual a PQC sin exigir un "día D": manifiestos firmados con clásico, híbrido o solo PQC, según el nivel de confianza.
4.  Resistencia a **downgrade** y a **stripping** de firmas.
5.  Reutilizar estándares existentes (JWS, JWK, JCS, FIPS 204/205) en lugar de inventar formatos.

Fuera de alcance: cifrado y acuerdo de claves (ML-KEM y TLS híbrido), que se recomiendan para el transporte pero no se especifican aquí; formato de credenciales verificables (delegado a W3C VC 2.0, ver A.13); firma de pagos (autoridad del PSP).

### A.2 Principios de diseño

1.  **Se firma el objeto, no su serialización.** La firma cubre la forma canónica del objeto JSON (RFC 8785, JCS). Los bytes de un archivo YAML nunca se firman.
2.  **Envelope estándar.** Cada firma es un objeto JWS (RFC 7515) con payload separado (*detached*). No se define un formato propio de firma.
3.  **Algoritmo por identificador, nunca por inferencia.** El verificador decide qué algoritmos acepta mediante una *allowlist* propia; el objeto firmado no puede ampliar esa lista.
4.  **La política de firma está dentro del contenido firmado** y además se fija fuera de banda (estado *sticky* del verificador, ver A.11).
5.  **Sin oráculo de firma.** La emisión de firmas es local al titular de la clave. NCP **no** define una capacidad de red del tipo `signature.sign`, porque expondría un oráculo de firma y desplazaría la autoridad de la entidad.
6.  **Claves públicas fuera del objeto.** Las claves se publican en un *NCP Key Set* firmado; no se aceptan claves embebidas en la cabecera de la firma.
7.  **Diversidad de supuestos matemáticos** para anclas de confianza de larga vida (retículas + hash-based).

### A.3 Qué cambia con la amenaza cuántica

Las firmas no son confidenciales, por lo que el escenario "capturar hoy, descifrar después" **no** aplica a ellas. El riesgo es otro: un computador cuántico criptográficamente relevante (CRQC) podría derivar la clave privada a partir de una clave pública Ed25519, ECDSA o RSA y **falsificar firmas nuevas** para cualquier clave que siga siendo de confianza en ese momento.

Consecuencias de diseño:

-   La prioridad de migrar a PQC la determina **cuánto tiempo permanece confiable la clave**, no la sensibilidad del dato. Anclas de confianza, claves de registros, emisores de credenciales y claves de manifiesto de larga vida son prioritarias. Firmas de webhooks con validez de minutos son menos urgentes, aunque su clave siga siendo la misma.
-   Un manifiesto firmado con PQC es tan fuerte como la **cadena que vincula la clave con la entidad**. Si el key set se obtiene solo por TLS/WebPKI clásico (nivel T1), un atacante cuántico podría sustituirlo. Por eso, los niveles T2 o superiores deben vincular el key set mediante evidencia firmada con PQC (A.8, A.12).
-   Mientras existan verificadores que solo entienden algoritmos clásicos, la defensa contra un atacante que falsifica firmas clásicas depende de la firma PQC y del estado *sticky* (A.11). Una entidad que nunca publicó una firma PQC no puede defenderse retroactivamente.
-   Las funciones hash y MAC simétricos con ≥ 256 bits de salida/clave siguen siendo adecuados frente a Grover; no requieren migración inmediata.

### A.4 Canonicalización y perfil YAML

#### A.4.1 JSON

1.  La forma canónica es **JCS (RFC 8785)**.
2.  Los objetos firmados MUST cumplir el perfil **I-JSON (RFC 7493)**:
    -   UTF-8 válido; sin surrogates sueltos.
    -   Sin nombres de miembro duplicados: el parser MUST rechazar el documento.
    -   Enteros en el rango ±(2^53 − 1). Los importes monetarios ya son cadenas decimales (sección 15.1); los esquemas normativos SHOULD evitar números de coma flotante en datos firmados.
    -   Marcas de tiempo en RFC 3339, UTC, con sufijo `Z`.
3.  **No se aplica normalización Unicode.** El firmante firma las cadenas tal como están y el verificador no las normaliza.
4.  El payload firmado es `JCS(objeto − signatures)`, donde se elimina únicamente el miembro de nivel superior `signatures`.

#### A.4.2 YAML (perfil `NCP-YAML-1`)

YAML es solo formato de autoría. El flujo es `YAML → (perfil NCP-YAML-1) → JSON → JCS → firma`. Un archivo YAML puede contener el arreglo `signatures`, pero su verificación se hace sobre el JSON obtenido con este perfil.

El perfil `NCP-YAML-1` exige:

-   **YAML 1.2** con esquema *core/JSON-compatible*. Un parser YAML 1.1 MUST NOT usarse (por ejemplo, la carga segura por defecto de PyYAML es 1.1 y convierte `no`/`yes`/`on` en booleanos).
-   Un solo documento por archivo.
-   Claves de mapeo exclusivamente cadenas; claves duplicadas prohibidas.
-   **Prohibidos:** anchors, aliases, merge keys (`<<`), tags personalizados o explícitos fuera del esquema core, `!!binary`, `!!timestamp`, `!!set`, `!!omap`, valores `.inf` / `.nan`, enteros octales o hexadecimales.
-   Los valores ambiguos (fechas, versiones como `1.10`, códigos de país como `NO`) SHOULD escribirse entre comillas; tras la conversión, el resultado MUST ser un árbol JSON válido según A.4.1.
-   Un verificador que reciba YAML MUST convertirlo con este perfil y fallar con `NCP_CANON_ERROR` ante cualquier construcción prohibida.

Los endpoints `.well-known` y las APIs de intercambio publican **solo JSON**.

### A.5 Formato de firma

Cada elemento de `signatures[]` es un objeto JWS en *JSON Serialization* con payload separado:

``` json
{
  "protected": "<base64url(cabecera protegida)>",
  "signature": "<base64url(firma)>"
}
```

Reglas:

-   El miembro no protegido `header` MUST NOT aparecer.
-   `payload` no se incluye: es `JCS(objeto − signatures)` (A.4.1).
-   La entrada de firma (*signing input*) es `ASCII(BASE64URL(protected)) || '.' || BASE64URL(payload)`, conforme a RFC 7515.
-   `signatures` admite como máximo **8 entradas**; `protected` ≤ 4 KiB; `signature` ≤ 128 KiB (en base64url).
-   El orden de las entradas no es significativo.

Cabecera protegida (ejemplo decodificado):

``` json
{
  "alg": "ML-DSA-65",
  "kid": "ncp:key:sha256:Zs1q0v7e...",
  "typ": "ncp-manifest+jws",
  "iat": 1797163200,
  "ncp.sigset": ["Ed25519", "ML-DSA-65"],
  "crit": ["ncp.sigset"]
}
```

| Campo | Requisito | Descripción |
|---|---|---|
| `alg` | MUST | Identificador JOSE del algoritmo (A.6). |
| `kid` | MUST | Identificador de clave NCP (A.8). |
| `typ` | MUST | Separación de dominio. Valores: `ncp-manifest+jws`, `ncp-keyset+jws`, `ncp-operation+jws`, `ncp-event+jws`, `ncp-attestation+jws`. El verificador MUST rechazar una firma cuyo `typ` no corresponda al artefacto verificado. |
| `iat` | MUST | Momento de emisión (NumericDate). Es una afirmación del firmante; el tiempo confiable proviene de la atestación del registro (A.12). |
| `exp` | MAY | Vencimiento de la firma. |
| `ncp.sigset` | MUST si el perfil exige más de una firma | Lista de algoritmos del conjunto de firmas. Declarado en `crit`. |
| `crit` | MUST si hay parámetros críticos | Los verificadores NCP MUST entender todo parámetro listado. |

**Parámetros prohibidos** en la cabecera: `jwk`, `jku`, `x5u`, `x5c`, `x5t`, `zip` y `b64` (RFC 7797). Impiden que una firma traiga su propia clave o fuerce al verificador a hacer solicitudes salientes (SSRF, sección 22).

**Variante de dominio:** ML-DSA se usa en modo *puro* (no HashML-DSA) con contexto vacío; la separación de dominio la aporta `typ`, que forma parte del *signing input*.

Esquema JSON mínimo de una entrada y de la política (ilustrativo; los normativos irán en `schemas/signature/`):

``` json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "NCP Signature Entry",
  "type": "object",
  "required": ["protected", "signature"],
  "additionalProperties": false,
  "properties": {
    "protected": { "type": "string", "pattern": "^[A-Za-z0-9_-]+$", "maxLength": 4096 },
    "signature": { "type": "string", "pattern": "^[A-Za-z0-9_-]+$", "maxLength": 131072 }
  }
}
```

``` json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "NCP Signature Policy",
  "type": "object",
  "required": ["profile", "mode", "required_algs", "keyset_uri"],
  "additionalProperties": false,
  "properties": {
    "profile": { "type": "string", "pattern": "^SIG-[A-Z][0-9]$" },
    "mode": { "enum": ["all", "threshold"] },
    "required_algs": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 8 },
    "min_pq": { "type": "integer", "minimum": 0, "maximum": 8 },
    "keyset_uri": { "type": "string", "format": "uri", "pattern": "^https://" },
    "effective_from": { "type": "string", "format": "date-time" }
  }
}
```

### A.6 Registro de algoritmos

Tamaños en bytes (clave pública / firma). Los niveles de seguridad NIST son referenciales.

| `alg` (JOSE) | Familia | Estándar | Seguridad | Clave pública | Firma | Estado en NCP |
|---|---|---|---|---|---|---|
| `Ed25519` | Curva elíptica | RFC 8032, FIPS 186-5 | ~128 bit clásico; **no PQ** | 32 | 64 | Verificar: **REQUIRED**. Firmar: RECOMMENDED como pata clásica |
| `ES256` | ECDSA P-256 | FIPS 186-5, RFC 7518 | **no PQ** | 64 | 64 | SHOULD verificar (soporte común en KMS/HSM). Codificación fija `r‖s`, nunca DER |
| `ES384` | ECDSA P-384 | FIPS 186-5, RFC 7518 | **no PQ** | 96 | 96 | OPTIONAL |
| `Ed448` | Curva elíptica | RFC 8032 | **no PQ** | 57 | 114 | OPTIONAL |
| `PS256` | RSASSA-PSS (≥ 3072 bit) | RFC 7518 | **no PQ** | n/a | n/a | OPTIONAL, solo compatibilidad |
| `RS256` | RSASSA-PKCS1-v1_5 | RFC 7518 | **no PQ** | n/a | n/a | DEPRECATED: solo verificar en legado |
| `ML-DSA-44` | Retículas (módulo) | FIPS 204, RFC 9964 | NIST cat. 2 | 1 312 | 2 420 | OPTIONAL |
| `ML-DSA-65` | Retículas (módulo) | FIPS 204, RFC 9964 | NIST cat. 3 | 1 952 | 3 309 | Verificar: **REQUIRED**. Firmar: **RECOMMENDED** (PQC por defecto) |
| `ML-DSA-87` | Retículas (módulo) | FIPS 204, RFC 9964 | NIST cat. 5 | 2 592 | 4 627 | SHOULD verificar; RECOMMENDED para T4 y anclas |
| `SLH-DSA-SHA2-128s` / `192s` / `256s` | Basada en hash (sin estado) | FIPS 205 | cat. 1 / 3 / 5 | 32 / 48 / 64 | 7 856 / 16 224 / 29 792 | OPTIONAL; RECOMMENDED para anclas de larga vida. Firma lenta, firma compacta |
| `SLH-DSA-SHA2-128f` / `192f` / `256f` | Basada en hash (sin estado) | FIPS 205 | cat. 1 / 3 / 5 | 32 / 48 / 64 | 17 088 / 35 664 / 49 856 | OPTIONAL. Firma rápida, firma grande |
| `FN-DSA-512` / `FN-DSA-1024` | Retículas NTRU | FIPS 206 (**borrador**) | cat. 1 / 5 | 897 / 1 793 | ≤ 666 / ≤ 1 280 | **RESERVED**: no aceptar hasta que FIPS 206 sea final |
| `ML-DSA-65-Ed25519`, `ML-DSA-65-ES256`, `ML-DSA-87-ES384`, etc. | Compuesto (PQ + clásico) | `draft-ietf-jose-pq-composite-sigs` | según componentes | suma | suma | **EXPERIMENTAL**: solo tras habilitación explícita |
| LMS / XMSS | Hash-based con estado | NIST SP 800-208 | n/a | n/a | n/a | **Fuera de alcance**: el estado compartido entre firmantes es un riesgo operativo |
| `HS256/384/512`, `none` | MAC / sin firma | RFC 7518 | n/a | n/a | n/a | **PROHIBITED** para firmas verificables públicamente (manifiestos, operaciones, eventos) |

Notas:

-   Una firma en base64url ocupa aproximadamente 4/3 de su tamaño binario: una firma ML-DSA-65 son unos 4 412 caracteres y su clave pública unos 2 603. Un manifiesto con firmas híbridas Ed25519 + ML-DSA-65 crece alrededor de 4,6 KB.
-   Para webhooks de PSP que ya usan HMAC con clave simétrica de ≥ 256 bits, el perfil del PSP se mantiene (sección 15.3); aquí no se exige migrarlo.
-   Estados: **REQUIRED** (toda implementación conforme debe soportarlo), **RECOMMENDED**, **SHOULD**, **OPTIONAL**, **DEPRECATED**, **EXPERIMENTAL**, **RESERVED**, **PROHIBITED**. El Security Council puede cambiar el estado de un algoritmo mediante una RFC corta sin reabrir el resto del protocolo.
-   Un algoritmo no listado MUST tratarse como no soportado.

### A.7 Perfiles de firma y política

Un **perfil de firma** es un conjunto nombrado de algoritmos que se exigen juntos.

| Perfil | Firmas exigidas | Uso previsto |
|---|---|---|
| `SIG-C1` Clásico | `Ed25519` | T0–T1, pruebas, interoperabilidad mínima. No cumple el objetivo PQ |
| `SIG-H1` Híbrido (recomendado en transición) | `Ed25519` **y** `ML-DSA-65` | Manifiestos T2+, operaciones R3–R4 |
| `SIG-P1` Solo PQC | `ML-DSA-65` | Cuando todos los verificadores objetivo soporten PQC |
| `SIG-H2` Alta garantía | `ES384` (o `Ed448`) **y** `ML-DSA-87` | T4, jurisdicciones o industrias con requisitos reforzados |
| `SIG-A1` Ancla de larga vida | `ML-DSA-87` **y** `SLH-DSA-SHA2-192s` (más una pata clásica opcional) | Claves raíz de registro, key sets, emisores de credenciales |
| `SIG-X1` Compuesto (experimental) | Un algoritmo compuesto de A.6 | Evaluación de interoperabilidad |

**Política de firma del emisor**, dentro del objeto firmado:

``` json
"trust": {
  "signature_policy": {
    "profile": "SIG-H1",
    "mode": "all",
    "required_algs": ["Ed25519", "ML-DSA-65"],
    "min_pq": 1,
    "keyset_uri": "https://business.example/.well-known/ncp/keys.json",
    "effective_from": "2026-12-13T00:00:00Z"
  }
}
```

-   `mode: "all"` es el valor por defecto: todas las firmas de `required_algs` MUST ser válidas.
-   `mode: "threshold"` exige al menos `min_pq` firmas PQC válidas **y** las firmas de `required_algs`; sirve para rotaciones de algoritmo.
-   No existe modo `any`: aceptar "cualquiera de" las firmas reduce la seguridad a la del eslabón más débil.
-   **Política efectiva del verificador** = la más restrictiva entre (a) la política local del verificador, (b) `trust.signature_policy` del objeto y (c) el estado *sticky* (A.11).
-   Cada verificador MUST poder configurar un perfil mínimo por nivel de confianza (T0–T4) y por nivel de riesgo (R0–R4).

Mínimos sugeridos como objetivo (propuesta a ratificar por el Security Council; la exigibilidad se gradúa según la tabla de transición de A.14):

| Contexto | Perfil mínimo sugerido |
|---|---|
| Manifiesto T0–T1 | `SIG-C1` (se recomienda `SIG-H1`) |
| Manifiesto T2–T3 | `SIG-H1` |
| Manifiesto T4 | `SIG-H2` o `SIG-P1` |
| Key set, atestación de registro, emisor de credenciales | `SIG-A1` (mínimo `SIG-H1`) |
| Operación R3 | `SIG-C1` (se recomienda `SIG-H1`) |
| Operación R4 | `SIG-H1` |
| Evento / webhook | `SIG-C1` (se recomienda `SIG-H1`) |

### A.8 Claves: NCP Key Set

#### A.8.1 Identificador de clave

``` text
kid = "ncp:key:sha256:" || base64url( SHA-256( JCS( miembros_públicos_requeridos ) ) )
```

Los miembros requeridos son `{crv, kty, x}` para `OKP`, `{crv, kty, x, y}` para `EC`, `{e, kty, n}` para `RSA` y `{alg, kty, pub}` para `AKP`. Para los tipos que RFC 7638 ya cubre, el resultado equivale a ese thumbprint codificado con prefijo NCP. Las claves ML-DSA y SLH-DSA se representan con `kty: "AKP"` y los parámetros `pub` / `priv` según RFC 9964 (reconfirmar al congelar).

#### A.8.2 Documento

Se publica en `https://<dominio>/.well-known/ncp/keys.json` (y opcionalmente en registros):

``` json
{
  "entity_id": "ncp:entity:co:business:example",
  "keyset": {
    "version": "0.1.0",
    "sequence": 7,
    "updated_at": "2026-12-13T12:00:00Z",
    "expires_at": "2027-03-13T12:00:00Z"
  },
  "keys": [
    {
      "kid": "ncp:key:sha256:AAAA...",
      "kty": "OKP", "crv": "Ed25519", "x": "<base64url>",
      "alg": "Ed25519", "use": "sig",
      "ncp": {
        "purposes": ["manifest", "operation", "event"],
        "status": "active",
        "not_before": "2026-12-13T00:00:00Z",
        "not_after": "2027-12-13T00:00:00Z"
      }
    },
    {
      "kid": "ncp:key:sha256:BBBB...",
      "kty": "AKP", "alg": "ML-DSA-65", "pub": "<base64url>", "use": "sig",
      "ncp": {
        "purposes": ["manifest", "operation", "event"],
        "status": "active",
        "not_before": "2026-12-13T00:00:00Z",
        "not_after": "2027-12-13T00:00:00Z"
      }
    }
  ],
  "signatures": []
}
```

Reglas:

-   El key set se firma con `typ: "ncp-keyset+jws"`. **Cada clave activa MUST firmar el key set** (prueba de posesión), para impedir que alguien adjunte una clave pública ajena. En T2+ se exige además una firma de un ancla de confianza (`SIG-A1` o mínimo `SIG-H1`).
-   `purposes` ⊆ {`manifest`, `operation`, `event`, `attestation`, `keyset`}. Una clave MUST NOT reutilizarse entre algoritmos distintos y SHOULD tener un único propósito.
-   `status`: `pending` (publicada antes de su uso; `not_before` futuro), `active`, `retired` (no emite firmas nuevas; sus firmas anteriores siguen siendo verificables mientras `iat ≤ retired_at`), `revoked` (con `revoked_at`, `compromised_since` opcional y `reason` ∈ `keyCompromise`, `superseded`, `cessation`, `cryptoDeprecated`).
-   Una clave nueva SHOULD publicarse como `pending` con antelación (propuesta: ≥ 7 días) para que las cachés la conozcan antes del primer uso.
-   Vigencia máxima propuesta: claves de operación y evento ≤ 12 meses; claves de manifiesto ≤ 24 meses; anclas con ceremonia propia y plazos más largos.
-   Los clientes y registros SHOULD cachear el key set con TTL ≤ 24 h y MUST invalidarlo ante `keyset.updated` o `key.revoked` (sección 19).
-   El `keyset_uri` MUST pertenecer al mismo origen que el `manifest_uri` o a un origen respaldado por evidencia de confianza T2+, y su descarga MUST aplicar las defensas SSRF de la sección 22.

#### A.8.3 Vinculación con niveles de confianza

| Nivel | Cómo se vincula el key set con la entidad |
|---|---|
| T0 | Sin vinculación. La firma solo prueba continuidad de clave |
| T1 | Control del dominio y publicación en `.well-known` sobre TLS. **Vulnerable a CRQC en la cadena TLS/WebPKI/DNS** |
| T2–T3 | Credencial verificable (VC 2.0) que referencia el `kid` o el hash del key set, firmada por un emisor con perfil `SIG-A1` o `SIG-H1` |
| T4 | Lo anterior más controles sectoriales y perfil `SIG-H2` o `SIG-P1` |

### A.9 Emisión de firmas

#### A.9.1 Interfaz del firmante (*Signer*)

El firmante es una interfaz **local** (librería, proceso o KMS/HSM), no una capacidad NCP de red:

``` text
sign(typ, object, profile | [kid...]) -> signatures[]
```

#### A.9.2 Algoritmo de emisión

1.  Validar el objeto contra su JSON Schema y verificar que no contiene secretos (sección 11.4).
2.  Para manifiestos y key sets: actualizar `updated_at`, **incrementar `sequence`** (monótono por entidad) y fijar `expires_at`.
3.  Fijar `trust.signature_policy` **antes** de firmar (queda cubierta por la firma).
4.  Eliminar cualquier `signatures` previo.
5.  Calcular `payload = JCS(objeto)`.
6.  Para cada algoritmo del perfil:
    1.  seleccionar una clave `active` con `purposes` compatible;
    2.  construir la cabecera protegida (`alg`, `kid`, `typ`, `iat`, y `ncp.sigset` / `crit` si el perfil es multi-firma);
    3.  calcular el *signing input* (A.5) y firmar con el backend de claves;
    4.  usar Ed25519 puro; ECDSA con `r‖s` de longitud fija; ML-DSA en modo puro, contexto vacío y **aleatoriedad "hedged"** (el modo por defecto de FIPS 204).
7.  **Autoverificar cada firma** con la clave pública antes de publicar. Detecta fallos de hardware, errores de integración y fallos inducidos.
8.  Insertar `signatures[]` y publicar el JSON. Si la fuente era YAML, conservarlo como fuente y regenerar el JSON con `NCP-YAML-1`.

#### A.9.3 Gestión de claves del firmante

-   Las claves privadas MUST residir en KMS/HSM o en almacenamiento protegido equivalente. Nunca en el repositorio ni en el manifiesto.
-   Para ML-DSA y SLH-DSA se prefiere la representación de clave privada por **semilla** donde el estándar la defina.
-   La rotación SHOULD ser solapada: publicar la clave nueva como `pending`, firmar con ambas durante la transición y retirar la antigua como `retired`.
-   **Migración de algoritmo:** añadir una clave nueva con el algoritmo nuevo (nunca "convertir" una clave), subir el perfil en `trust.signature_policy` y publicar un nuevo manifiesto con `sequence + 1`.
-   Ante compromiso: marcar `revoked` con `compromised_since`, emitir `key.revoked`, y reemitir manifiestos con una clave nueva.

### A.10 Verificación de firmas

#### A.10.1 Algoritmo normativo

**Entradas:** bytes del objeto (JSON o YAML), política local del verificador, hora actual `now`, resolvedor de claves, estado *sticky* por entidad.

1.  **Límites.** Rechazar si el objeto o `signatures` exceden los límites (A.5; objeto total propuesto ≤ 1 MiB) → `NCP_LIMIT_EXCEEDED`.
2.  **Parseo estricto.** JSON estricto (sin duplicados, UTF-8 válido, I-JSON). Si es YAML, aplicar `NCP-YAML-1` → `NCP_CANON_ERROR` ante cualquier violación.
3.  **Forma de `signatures`.** Debe ser un arreglo ≤ 8 con entradas válidas según su esquema → `NCP_SIG_MALFORMED`.
4.  **Payload.** Eliminar `signatures` y calcular `payload = JCS(objeto)`. Extraer `identity.id`, `manifest.sequence` y `trust.signature_policy`.
5.  **Cabecera de cada entrada.** Decodificar `protected` (base64url sin relleno) y parsear con JSON estricto. Exigir `alg`, `kid`, `typ`, `iat`. Rechazar parámetros prohibidos y `crit` no entendido. Exigir que `typ` corresponda al artefacto. Exigir que `alg` esté en la allowlist del verificador y no sea `PROHIBITED` ni `RESERVED` (`EXPERIMENTAL` solo si está habilitado) → `NCP_SIG_ALG_FORBIDDEN` / `NCP_SIG_ALG_UNSUPPORTED`.
6.  **Resolución de clave.** Obtener el key set de la entidad (con defensas SSRF), verificar el propio key set (A.8.2) y localizar `kid`. Exigir `clave.alg == cabecera.alg`, `use == "sig"`, `purposes` compatible, `not_before ≤ iat ≤ not_after`, `iat ≤ now + skew`, `exp > now − skew` si existe, y estado `active` o `retired` con `iat ≤ retired_at`. Una clave `revoked` invalida la firma si `iat ≥ compromised_since` (o siempre, si ese dato no existe) → `NCP_SIG_KEY_UNKNOWN` / `NCP_SIG_KEY_REVOKED` / `NCP_SIG_KEY_EXPIRED`. Tolerancia de reloj `skew` por defecto: 300 s.
7.  **Verificación criptográfica** del *signing input* con comprobaciones estrictas:
    -   Ed25519: verificación estricta (RFC 8032), rechazando `S` no canónica.
    -   ECDSA: `r‖s` de longitud fija; rechazar DER.
    -   ML-DSA / SLH-DSA: longitudes exactas de clave y firma; modo puro; contexto vacío.
    -   Resultado inválido → `NCP_SIG_INVALID`.
8.  **Política.** Calcular la política efectiva (A.7). Exigir que cada algoritmo requerido tenga al menos una firma válida de claves distintas, que `ncp.sigset` sea coherente con la política y que se alcance `min_pq`. Una firma con algoritmo desconocido que la política **no** exige se ignora con advertencia; si la política la exige, falla → `NCP_SIG_POLICY_UNSATISFIED`.
9.  **Frescura y anti-rollback.** Exigir `expires_at > now`. Exigir `manifest.sequence ≥ última_vista` para esa entidad; si es igual y el digest difiere, es equivocación (*equivocation*) → `NCP_SIG_ROLLBACK` / `NCP_SIG_STALE`.
10. **Estado sticky.** Solo tras éxito completo, actualizar `última_vista` y, si procede, el indicador `pq_required` (A.11).
11. **Resultado** (A.10.2).

Un verificador MUST NOT fallar de forma abierta (*fail-open*): cualquier error de red, de parseo o de key set resulta en `verified: false`.

#### A.10.2 Resultado de verificación

``` json
{
  "verified": true,
  "checked_at": "2026-12-13T12:00:05Z",
  "object": {
    "typ": "ncp-manifest+jws",
    "entity_id": "ncp:entity:co:business:example",
    "digest": "sha256:9f2c...e41a",
    "sequence": 7
  },
  "policy": {
    "effective_profile": "SIG-H1",
    "satisfied": true,
    "pq_signatures_valid": 1
  },
  "signatures": [
    { "kid": "ncp:key:sha256:AAAA...", "alg": "Ed25519", "status": "valid", "key_status": "active" },
    { "kid": "ncp:key:sha256:BBBB...", "alg": "ML-DSA-65", "status": "valid", "key_status": "active" }
  ],
  "trust_level_supported": "T1",
  "warnings": []
}
```

Códigos de error normalizados: `NCP_LIMIT_EXCEEDED`, `NCP_CANON_ERROR`, `NCP_SIG_MALFORMED`, `NCP_SIG_ALG_UNSUPPORTED`, `NCP_SIG_ALG_FORBIDDEN`, `NCP_SIG_KEY_UNKNOWN`, `NCP_SIG_KEY_EXPIRED`, `NCP_SIG_KEY_REVOKED`, `NCP_SIG_INVALID`, `NCP_SIG_POLICY_UNSATISFIED`, `NCP_SIG_DOWNGRADE`, `NCP_SIG_STALE`, `NCP_SIG_ROLLBACK`, `NCP_KEYSET_UNREACHABLE`.

`verified: true` significa que el objeto es auténtico respecto a las claves que la entidad publicó y al nivel de confianza evaluado. **No** certifica que las capacidades declaradas sean reales (sección 11.4) ni sustituye la autorización (sección 14.3).

#### A.10.3 Capacidad `manifest.verify`

Se añade `manifest.verify` a la categoría Trust (sección 10) como servicio de conveniencia de registros y gateways. Devuelve el resultado de A.10.2. Su respuesta **no es autoritativa**: los clientes con riesgo R3 o superior SHOULD verificar localmente (sección 12.2).

### A.11 Protección contra downgrade y stripping

1.  **Política firmada.** `trust.signature_policy` forma parte del contenido firmado. Quitar una firma sin modificar la política produce `NCP_SIG_POLICY_UNSATISFIED`.
2.  **`ncp.sigset`.** Cada firma de un conjunto declara los algoritmos de todo el conjunto. Detecta eliminación parcial por un atacante que no puede falsificar firmas.
3.  **Estado *sticky* `pq_required`.** Tras verificar con éxito un manifiesto cuya política exige PQC (`min_pq ≥ 1`), el verificador (cliente o registro) MUST recordarlo por entidad y rechazar manifiestos posteriores con política más débil → `NCP_SIG_DOWNGRADE`. Para retirar el estado se exige reverificación fuera de banda (T3+) o una RFC de transición. Retención propuesta ≥ 12 meses; los registros SHOULD publicar `pq_required` en el índice de la entidad.
4.  **Anti-rollback.** `manifest.sequence` monótono y rechazo de equivocación (mismo `sequence`, distinto digest).
5.  **Allowlist del verificador.** Los algoritmos aceptados nunca se infieren del objeto, ni de la clave, ni de un registro externo.
6.  **Sin confusión de algoritmo.** El `alg` de la cabecera debe coincidir con el `alg` declarado en la clave.

Límite inherente: frente a un atacante con CRQC, un manifiesto de una entidad que **nunca** publicó una firma PQC no puede protegerse retroactivamente. Por eso se recomienda publicar firmas híbridas con antelación en las entidades de larga vida.

### A.12 Longevidad de la evidencia

-   **Atestación de registro.** Al aceptar un manifiesto, un registro SHOULD emitir una atestación (`typ: ncp-attestation+jws`) sobre `{manifest_digest, keyset_digest, sequence, received_at, verification_result, registry_id}` con perfil mínimo `SIG-H1` (idealmente `SIG-A1`). Esa atestación aporta el tiempo confiable que el campo `iat` del firmante no ofrece.
-   **Renovación.** Antes de que un algoritmo pase a `DEPRECATED`, los registros SHOULD añadir una **contrafirma PQC** sobre la atestación anterior (renovación de evidencia, en el espíritu de RFC 4998), de modo que las firmas históricas conserven valor probatorio.
-   **Transparencia (futuro).** Un log de transparencia basado en árboles de Merkle (estilo RFC 9162) es compatible con firmas hash-based; queda como extensión opcional, no requerida en 0.1.x.

### A.13 Aplicación por tipo de artefacto

| Artefacto | `typ` | Dónde van las firmas | Validez típica | Notas |
|---|---|---|---|---|
| Manifiesto | `ncp-manifest+jws` | `signatures` de nivel superior | hasta `expires_at` (≤ 90 días, propuesta) | Incluye `sequence`, `expires_at`, `trust.signature_policy` |
| Key Set | `ncp-keyset+jws` | `signatures` de nivel superior | hasta `keyset.expires_at` | Firma de cada clave activa más ancla en T2+ |
| Solicitud de operación | `ncp-operation+jws` | `signatures` de nivel superior | ≤ 5 min | Se vincula a `operation_id`, `entity_id` (audiencia), `idempotency_key`, `created_at`, `expires_at` |
| Evento / webhook | `ncp-event+jws` | `signatures` en el envelope | ≤ 5 min más deduplicación por `event_id` | Aplica la regla de no asumir *exactly-once* (sección 19) |
| Atestación de registro | `ncp-attestation+jws` | `signatures` de nivel superior | larga | Ver A.12 |
| Credencial verificable | (W3C) | Mecanismo de seguridad de VC 2.0 | según emisor | Recomendado **VC-JOSE-COSE**, que reutiliza este registro de algoritmos y por tanto los perfiles `SIG-*` |

Reglas adicionales:

-   Solicitudes de operación y eventos MUST incluir `expires_at`; los receptores MUST rechazar objetos vencidos o con `created_at` fuera de la tolerancia de reloj.
-   RFC 9421 (HTTP Message Signatures) no se usa como mecanismo principal porque no cubre de forma estable los algoritmos PQC; los metadatos HTTP relevantes se vinculan mediante el propio objeto firmado.
-   Los webhooks de PSP pueden conservar el esquema de autenticación del proveedor (sección 15.3). Esto no cambia la firma del evento NCP que el backend del negocio emita hacia sus consumidores.

### A.14 Transición propuesta

Las fases no fijan fechas; el Security Council las ratifica por RFC.

| Fase | Emisores | Verificadores | Registros |
|---|---|---|---|
| 0. Borrador (actual) | Pueden firmar `SIG-C1`; en pruebas SHOULD publicar `SIG-H1` | MUST verificar `Ed25519` y `ML-DSA-65` | Validan y exponen `pq: true/false` |
| 1. Híbrido por defecto | `SIG-H1` para manifiestos nuevos | Política mínima por nivel T/R (A.7) | Estado *sticky*, atestaciones `SIG-H1` |
| 2. PQC en confianza alta | T3 y T4 MUST incluir PQC; T2 SHOULD | Rechazan T3+ sin PQC | Anclas `SIG-A1` |
| 3. Clásico deprecado | Solo PQC o híbrido | `SIG-C1` genera advertencia | Contrafirmas PQC de renovación |
| 4. PQC por defecto | `SIG-P1` por defecto; la pata clásica es opcional | Clásico solo con habilitación explícita | Retiro gradual del clásico |

Como referencia externa, el borrador NIST IR 8547 propone deprecar los algoritmos de clave pública vulnerables a CRQC hacia 2030 y prohibirlos hacia 2035. Su versión vigente debe revisarse al ratificar las fases.

### A.15 Consideraciones de implementación

-   **Bibliotecas.** Preferir implementaciones auditadas: OpenSSL ≥ 3.5, AWS-LC, BoringSSL, liboqs; en Rust, `ed25519-dalek` (con verificación estricta), `p256` y crates de ML-DSA (por ejemplo `ml-dsa` o `aws-lc-rs`); en TypeScript, `node:crypto` según la versión de Node o las librerías `@noble/*`; en Python, `cryptography` más un binding de liboqs. La disponibilidad de ML-DSA y SLH-DSA varía por versión: verificar en cada release.
-   **KMS / HSM.** Varios proveedores de nube ya ofrecen ML-DSA o lo tienen en vista previa. Debe verificarse la disponibilidad real por proveedor y región antes de depender de ello.
-   **Tamaño.** Las firmas PQC aumentan el ancho de banda: respetar los límites de A.5, comprimir en transporte y no incrustar claves en cada firma.
-   **Rendimiento de verificación.** ML-DSA verifica rápido; SLH-DSA firma lento (variantes `s`) o genera firmas grandes (variantes `f`). Reservar SLH-DSA para anclas y atestaciones, no para tráfico de alto volumen.
-   **Canalización.** Usar siempre una librería JCS conforme y probarla con los vectores de `conformance/signatures/`. Las diferencias de serialización de números entre lenguajes son la causa más frecuente de fallos de verificación.
-   **Transporte.** Se recomienda TLS 1.3 con intercambio híbrido post-cuántico (por ejemplo, X25519 + ML-KEM) donde el stack lo soporte. No sustituye las firmas de este anexo.

### A.16 Conformidad y vectores de prueba

**C0 — Manifest Compatible** (sección 23) incorpora:

-   canonicalización JCS correcta;
-   perfil `NCP-YAML-1` aplicado en la conversión;
-   verificación de `Ed25519` y `ML-DSA-65`;
-   aplicación del algoritmo A.10.1 y de los códigos de error de A.10.2.

**C2-PQSIG** (nuevo perfil de conformidad): emisión y verificación de `SIG-H1`, `SIG-A1`, estado *sticky*, rotación y revocación de claves, y atestaciones de registro.

Casos de prueba mínimos en `conformance/signatures/`:

| Categoría | Casos |
|---|---|
| Positivos | Manifiesto `SIG-C1`, `SIG-H1`, `SIG-P1`, `SIG-A1`; YAML equivalente a JSON; rotación solapada |
| Canonicalización | Orden de claves, Unicode, números extremos, duplicados rechazados, `signatures` ignorado en el payload |
| YAML | Anchors, aliases, merge keys, tags, `no`/`NO`, octales, documentos múltiples |
| Manipulación | Payload alterado, firma truncada, cabecera alterada, `typ` incorrecto, `alg` intercambiado, `alg: none`, claves embebidas (`jwk`) |
| Política | Firma PQC eliminada, política debilitada, `ncp.sigset` inconsistente, `min_pq` no alcanzado |
| Claves | Clave desconocida, expirada, `pending` usada antes de `not_before`, `retired` con `iat` posterior, `revoked`, longitudes incorrectas |
| Estado | Rollback de `sequence`, equivocación, downgrade tras `pq_required` |
| Límites | Más de 8 firmas, firma sobredimensionada, manifiesto > límite |
| Interoperabilidad | Cada firma emitida por la implementación A (Node.js) se verifica en la B (Rust) y viceversa, para todos los algoritmos REQUIRED |

### A.17 Estándares de referencia y estado

El estado se verificó a 2026-12-13 donde se indica; el resto se basa en conocimiento previo y debe reconfirmarse al congelar la RFC.

| Referencia | Uso | Estado |
|---|---|---|
| RFC 8785 (JCS) | Canonicalización JSON | Informational. No reverificado |
| RFC 7493 (I-JSON) | Restricciones de entrada | Standards Track. No reverificado |
| RFC 7515 / 7517 / 7518 / 8037 (JWS, JWK, JWA, OKP) | Envelope y claves | Standards Track. No reverificado |
| RFC 8032 / FIPS 186-5 | Ed25519, ECDSA | Finales. No reverificado |
| Identificadores `alg` completamente especificados para Ed25519 y Ed448 (RFC 9864) | Nombres JOSE de las curvas | No reverificado; confirmar contra el registro IANA de JOSE |
| FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA) | PQC por retículas y por hash | **Finales** (agosto de 2024) |
| RFC 9964 | ML-DSA en JOSE y COSE | **Proposed Standard** (verificado) |
| RFC 9881 / RFC 9882 | ML-DSA en X.509 y CMS | **Proposed Standard** (verificado); relevantes si se adoptan certificados X.509 en T3 |
| FIPS 206 (FN-DSA) | Retículas NTRU compactas | **Borrador**; versión final esperada entre finales de 2026 y principios de 2027 según fuentes secundarias (verificado). No usar en producción hasta la versión final |
| `draft-ietf-jose-pq-composite-sigs` | Firmas compuestas en JOSE/COSE | **Borrador** WG, revisión 06 de octubre de 2026 (verificado) |
| SLH-DSA en JOSE/COSE | Nombres `alg` de SLH-DSA | Estado no verificado; confirmar el documento IETF y el registro IANA antes de fijar nombres |
| NIST SP 800-208 | LMS / XMSS | Final. Excluido (A.6) |
| NIST IR 8547 | Calendario de transición PQC | Versión vigente por verificar |
| W3C VC 2.0 y VC-JOSE-COSE | Credenciales | Por verificar versión estable y perfiles |

Antes de congelar `NCP-0013` MUST confirmarse cada estado y el registro IANA de JOSE, y no deben tratarse borradores como dependencias definitivas (sección 21).

### A.18 Asuntos abiertos

-   Adopción de algoritmos compuestos frente a firmas dobles independientes, una vez que `draft-ietf-jose-pq-composite-sigs` sea RFC.
-   Nombres `alg` finales y `kty` de SLH-DSA y confirmación del uso de `AKP` y de su *thumbprint* (A.8.1).
-   Inclusión de FN-DSA tras la publicación final de FIPS 206.
-   Límites de tamaño definitivos (A.5, A.10.1) y vigencias de claves y manifiestos.
-   Política de retención y reinicio del estado *sticky* (A.11).
-   Autoridad de tiempo confiable (atestación de registro, RFC 3161 o log de transparencia).
-   Revocación: latencia aceptable y mecanismo de propagación entre registros federados.
-   Uso de certificados X.509 (RFC 9881) como evidencia en T3/T4.
-   Perfil de webhooks de PSP con MAC frente a firmas asimétricas.
-   Ceremonia de claves raíz para anclas `SIG-A1`.
-   Vectores de prueba normativos para el perfil `NCP-YAML-1`.

## Anexo B — Registry y descubrimiento federado (NCP-0004)

**Estado:** Draft / Experimental. Contenido inicial de la RFC `NCP-0004 Registry & Federated Discovery`. Depende de NCP-0003 (Manifest), NCP-0006 (Trust & Identity) y NCP-0013 (Anexo A, firmas).

### B.1 Definición y alcance

El **Registry** es un directorio firmado y verificable de entidades comerciales. Responde tres preguntas:

1.  ¿Quién existe?
2.  ¿Qué declara que puede hacer?
3.  ¿Cuánto se puede confiar en esa declaración?

Es el análogo comercial de un registro de paquetes (estilo npm): las entidades publican manifiestos versionados y firmados; los consumidores los resuelven, los buscan y los verifican. A diferencia de un registro de paquetes, lo central es **descubrir y resolver**, y los manifiestos **caducan** (`expires_at`).

El Registry **no** hace lo siguiente (secciones 4 y 12):

-   Confirmar disponibilidad, precio final o aceptación de una operación.
-   Crear o confirmar reservas, ni tocar pagos.
-   Modificar lo que la entidad declaró.
-   Firmar en nombre de una entidad. Solo puede emitir **atestaciones propias** sobre lo que verificó (A.12).

### B.2 Un producto, dos ejes de configuración

Un registro público y uno privado son **el mismo software** con distinta configuración:

| Eje | Valores | Efecto |
|---|---|---|
| Visibilidad | `public`, `private` | Quién puede leer, buscar y federar. En `private` toda lectura requiere autenticación |
| Política de confianza | nivel T mínimo para listar, perfiles de firma aceptados (`SIG-*`), pares seguidos | Qué entra al índice y con qué piso de confianza |

Despliegues típicos:

| Tipo | Descripción |
|---|---|
| Público | Cualquiera publica en T0; niveles de confianza visibles; lectura abierta con *rate limits* |
| Privado | Cadena, consorcio o red B2B. Autenticación OIDC o mTLS; la búsqueda se filtra por quien consulta |
| Híbrido | Un privado que sigue a uno o varios públicos como *upstream*, cada uno con su política |
| Regional | Nodo por jurisdicción, alineado con `NCP-JUR-*` |
| Autoalojado de una entidad | `/.well-known/ncp/manifest.json` actúa como un registro de una sola entidad |

**Una instancia = un registro = una base de datos.** No se define multi-tenancy dentro de una misma base en 0.1.x (ADR-0003 del repositorio).

### B.3 Modelo conceptual

| Concepto | Descripción |
|---|---|
| **Entity** | Participante económico con identificador `ncp:entity:…`, estado, nivel de confianza y dominio verificado (si lo tiene) |
| **Publisher** | Sujeto autorizado a publicar por una entidad (`owner`, `publisher`, `viewer`). Una agencia o integrador puede publicar sin ser la entidad |
| **Manifest version** | Versión **inmutable** y firmada de un manifiesto, con `sequence` monótono y resultado de verificación |
| **Key set** | Documento firmado con las claves públicas de la entidad (Anexo A.8) y su proyección en claves individuales |
| **Attestation** | Constancia firmada del propio registro: "recibí y verifiqué esto en esta fecha" |
| **Change log** | Bitácora append-only, encadenada por hash, con numeración monótona. Alimenta la federación |
| **Checkpoint** | Resumen firmado de la bitácora hasta una secuencia dada |
| **Peer** | Otro registro al que se sigue o con el que se federa |
| **Imported ref** | Referencia importada de un par, con su procedencia y su verificación local |

Esquema de referencia en PostgreSQL: `apps/registry-api/migrations/` del repositorio.

### B.4 Identificadores y namespaces (propuesta)

Esta propuesta cierra parcialmente la sección 7 y queda sujeta a ratificación.

1.  **Formato:** `ncp:entity:<jur>:<tipo>:<slug>`, donde `<jur>` es ISO 3166-1 alfa-2 en minúsculas, `<tipo>` ∈ {`business`, `individual`, `organization`} y `<slug>` cumple `[a-z0-9]+(-[a-z0-9]+)*`, de 3 a 63 caracteres.
2.  **Autoridad de asignación:** el registro que acepta por primera vez la reclamación asigna el identificador en su espacio de nombres (*home registry*). Un identificador es único **dentro de su autoridad**.
3.  **Anclaje a dominio:** desde T1, la entidad queda vinculada a un `home_domain` verificado. El par (identificador, dominio) es lo que usa la federación para detectar colisiones.
4.  **Colisiones entre registros:** nunca se fusionan. Un registro que recibe el mismo identificador con distinto dominio o distinto key set lo marca como `conflict` y lo expone con el calificador de autoridad. La política local decide el orden; por defecto: mayor nivel de confianza, luego reclamación verificada más antigua.
5.  **Slugs reservados y similitud:** al registrar, el registro rechaza slugs reservados (marca, sistema, suplantación) y evalúa la similitud con slugs existentes (*typosquatting*). Una similitud alta exige revisión.
6.  **Provisionalidad de T0:** un slug T0 puede ser reclamado por quien verifique el dominio correspondiente tras una ventana de disputa (propuesta: 30 días).
7.  **Renombrado:** el identificador es inmutable. Un cambio de nombre comercial se refleja en `name`, no en el identificador; una migración de identificador se publica como alias con `superseded_by`.
8.  **Espacios privados:** un identificador de un registro privado **nunca** se resuelve contra un registro público (B.9).

### B.5 Ciclo de vida

``` text
submitted ──verificación──► verified ──política de listado──► listed
    │                           │                               │
    └──────────── withdrawn ◄───┴──── suspended ◄───────────────┤
                                                                ▼
                                               expired ──renovación──► listed
```

| Estado | Significado |
|---|---|
| `submitted` | Entidad registrada; manifiesto aún no verificado |
| `verified` | Firma y política del manifiesto verificadas |
| `listed` | Aparece en búsqueda y resolución |
| `suspended` | Retirada temporal por el operador (abuso, disputa, revocación de claves) |
| `expired` | El manifiesto vigente caducó; deja de aparecer en búsqueda sin intervención humana |
| `withdrawn` | Retirada por el titular; se conserva el historial |

Reglas:

-   Los manifiestos caducan solos; un proceso periódico marca como `expired` y registra `manifest.expired` en la bitácora.
-   Los manifiestos y key sets son inmutables: solo cambia su estado (`current` → `superseded` / `expired`).
-   Un cambio de estado de una entidad genera una entrada en la bitácora.

### B.6 APIs

Tres contratos, todos bajo `/v1` y con errores en Problem Details con códigos NCP (Anexo A.10.2).

**Publisher API** (autenticada; exige delegación vigente sobre la entidad):

| Método y ruta | Descripción |
|---|---|
| `POST /v1/entities` | Registrar una entidad (reserva identificador, evalúa similitud) |
| `POST /v1/entities/{id}/domain-challenges` | Crear un desafío de dominio (`dns_txt` o `well_known`) |
| `POST /v1/entities/{id}/domain-challenges/{cid}/verify` | Verificar el desafío |
| `POST /v1/entities/{id}/keysets` | Publicar un key set firmado |
| `POST /v1/entities/{id}/manifests` | Publicar un manifiesto firmado (B.7) |
| `PUT /v1/entities/{id}/publishers/{subject}` | Delegar publicación |
| `DELETE /v1/entities/{id}` | Retirar la entidad |

**Discovery API** (anónima en registros públicos, con *rate limits*):

| Método y ruta | Descripción |
|---|---|
| `GET /v1/resolve/{ncp_id}` | Resolver un identificador a su manifiesto vigente y evidencia |
| `GET /v1/entities/{id}` | Ficha de la entidad, nivel de confianza y estado |
| `GET /v1/entities/{id}/manifest` | Manifiesto vigente (`ETag` = digest) |
| `GET /v1/entities/{id}/manifests/{sequence}` | Versión histórica |
| `GET /v1/entities/{id}/keyset` | Key set vigente |
| `GET /v1/search` | Búsqueda por `q`, `profile`, `operation`, `jurisdiction`, `min_trust`, `language`, `currency` |
| `GET /.well-known/ncp/registry.json` | Metadatos del registro: identificador, visibilidad, perfiles aceptados, claves del registro |

**Federation API**:

| Método y ruta | Descripción |
|---|---|
| `GET /v1/changes?since={seq}&limit={n}` | Bitácora con `prev_hash` y `entry_hash` |
| `GET /v1/checkpoints/latest` | Último checkpoint firmado |
| `GET /v1/checkpoints/{seq}` | Checkpoint por secuencia |
| `GET /v1/revocations?since={seq}` | Subconjunto de revocaciones, con prioridad |

Las respuestas de la Discovery API incluyen siempre la evidencia mínima para verificar localmente (manifiesto firmado, key set y atestación), de modo que un cliente de riesgo R3 o superior no tenga que confiar en el registro (A.10.3).

### B.7 Publicación de un manifiesto

Un `POST /v1/entities/{id}/manifests` ejecuta, en una sola transacción:

1.  Autenticar al publisher y comprobar delegación vigente.
2.  Aplicar límites de tamaño y rate limit.
3.  Verificar el manifiesto con el algoritmo de A.10.1, resolviendo el key set de la entidad.
4.  Evaluar la política efectiva: política de la instancia, `trust.signature_policy` del manifiesto y estado *sticky* `pq_required` de la entidad.
5.  Comprobar `sequence` (estrictamente creciente) y `expires_at` (propuesta: ≤ 90 días).
6.  Calcular el nivel de confianza alcanzado (A.8.3) y comprobar el mínimo exigido para listar.
7.  Insertar la versión inmutable y marcar la anterior como `superseded`.
8.  Actualizar la entidad y el índice de búsqueda.
9.  Emitir una atestación firmada por el registro.
10. Registrar `manifest.updated` en la bitácora.

La publicación es **idempotente por digest**: reenviar el mismo manifiesto devuelve la misma versión. Un `sequence` repetido con distinto digest es equivocación y se rechaza con `NCP_SIG_ROLLBACK`.

Un fallo de cualquier paso revierte todo; no existen estados parciales.

### B.8 Federación

La federación es **pull**, sin P2P ni consenso distribuido (sección 25).

**Bitácora encadenada.** Cada entrada lleva `prev_hash` y `entry_hash`:

``` text
entry_hash = hex( SHA-256( prev_hash || "|" || seq || "|" || kind || "|" || ncp_id || "|" || ref_digest_or_empty ) )
```

La primera entrada usa `prev_hash` = 64 ceros. Los pares recomputan la cadena. Los números `seq` son monótonos pero pueden tener huecos.

**Checkpoints.** Periódicamente el registro firma `{registry_id, seq_upto, root_hash, issued_at}` (`typ: ncp-attestation+jws`, perfil mínimo `SIG-H1`, idealmente `SIG-A1`).

**Algoritmo del consumidor** (por cada par seguido):

1.  Obtener los cambios con `since = last_seq`.
2.  Verificar la continuidad de la cadena de hashes.
3.  Verificar la firma del checkpoint más reciente con las claves del par (fijadas fuera de banda o por TOFU con alerta ante cambios).
4.  Para cada cambio de manifiesto: obtener el manifiesto y **verificarlo localmente** (A.10.1). Nunca se hereda el resultado de verificación del par.
5.  Aplicar el piso de confianza y los perfiles aceptados configurados para ese par.
6.  Guardar la procedencia: par de origen, secuencia remota, fecha de recepción y resultado local.
7.  Procesar primero las revocaciones.

**Reglas:**

-   No hay confianza automática ni transitiva entre registros (12.2).
-   **Detección de vista dividida:** si dos pares muestran checkpoints incompatibles para la misma secuencia, se registra una alerta y se suspende el par hasta revisión.
-   Un par que falla recibe reintentos con espera exponencial; no bloquea al resto.
-   Un registro privado puede seguir a uno público; el inverso solo ocurre con acuerdo explícito.

### B.9 Enrutamiento y confusión de dependencias

Los clientes configuran explícitamente qué espacio de nombres resuelve en qué registro:

``` toml
# ncp-registries.toml (cliente)
[default]
registry = "https://registry.example.org"

[scopes]
"ncp:entity:co:*"        = "https://registry.example.org"
"ncp:entity:co:business:hotel-*" = "https://registry.hotelgroup.example"   # privado

[policy]
private_scopes_never_public = true
pin_authority = true          # una entidad conocida solo se resuelve en su autoridad
```

Reglas:

-   Un espacio de nombres asignado a un registro privado MUST NOT resolverse contra un registro público, ni siquiera como *fallback*.
-   Con `pin_authority`, una entidad ya resuelta solo se acepta de su autoridad; una respuesta de otro registro se trata como conflicto.
-   Los resultados de búsqueda indican siempre la autoridad de origen.

### B.10 Política de confianza de la instancia

La instancia configura:

-   Nivel mínimo para aparecer en búsqueda (`min_trust_level`).
-   Perfiles de firma aceptados y mínimos por nivel T0–T4 (A.7).
-   Reglas de listado (verificación de dominio, revisión humana opcional).
-   Pares seguidos, con piso de confianza individual.
-   Política de disputas y suspensión.

Toda decisión de suspensión o retirada queda en la bitácora y en el registro de auditoría.

### B.11 Visibilidad y control de acceso

| Rol | Alcance |
|---|---|
| Anónimo | Solo lectura, y solo en registros `public` |
| Lector autenticado | Lectura y búsqueda en registros `private`, con filtrado por pertenencia |
| `viewer` de una entidad | Lectura de estados internos de esa entidad |
| `publisher` | Publica manifiestos y key sets de esa entidad |
| `owner` | Lo anterior más delegación y retirada |
| Operador del registro | Suspensión, política, pares |

La autenticación usa OIDC (el `sub` del JWT identifica al publisher). La federación entre registros privados SHOULD usar mTLS o tokens de servicio. **El frontend nunca consulta la base de datos directamente:** todo pasa por la API, que aplica estas reglas.

### B.12 Arquitectura de referencia

``` text
 Apps / Agentes IA / Registry Web (Vue)
                │  HTTPS
                ▼
        ┌───────────────────┐        ┌─────────────────────┐
        │   registry-api    │───────►│  Supabase Postgres  │
        │  (rdd, Rust)      │  sqlx  │  schema `registry`  │
        └─────┬─────────┬───┘        └─────────────────────┘
              │         │
     workers  │         │ firma de atestaciones y checkpoints
   (rdd-jobs) ▼         ▼
 crawler/vencimiento   KMS/HSM
 federación (pull)
```

-   **Backend:** el framework `rdd` (Rust, Axum por defecto, DDD en cuatro capas por módulo). Módulos iniciales: `entities`, `manifests`, `keysets`, `federation`.
-   **Base de datos:** PostgreSQL gestionado por Supabase, con el adaptador `rdd-postgres`. Las migraciones SQL versionadas se aplican con `rdd migrate`. No se usa `supabase db push`.
-   **Conexión:** un backend persistente usa conexión **directa** (IPv6 o con el complemento IPv4) o el pooler compartido en **modo sesión**. El modo transacción no admite sentencias preparadas ni bloqueos de sesión, así que no se usa para `rdd migrate` ni para un servidor persistente (ADR-0002 del repositorio).
-   **Frontend:** el Registry Web (Vue 3 con TanStack: Query, Router y Table) se define después; la primera versión es una consola de lectura y publicación sobre la API.
-   **Trabajos en segundo plano:** vencimiento de manifiestos, verificación de dominio, *crawl* de manifiestos y sincronización con pares, con idempotencia (entrega al menos una vez).
-   **Lecturas públicas:** pueden servirse desde CDN, porque el contenido está firmado y un espejo no confiable no puede alterarlo sin romper la verificación.
-   **Privilegios:** `registry-api` se conecta con un rol propio de mínimo privilegio. Las tablas tienen RLS activado y sin acceso para los roles `anon` y `authenticated` de Supabase.

### B.13 Seguridad y abuso

| Amenaza | Control |
|---|---|
| Negocios falsos y suplantación | Niveles T0–T4, desafío de dominio, slugs reservados, similitud |
| Typosquatting | Similitud trigram al registrar; revisión humana sobre un umbral |
| Toma de cuenta de un publisher | Delegación explícita, OIDC, registro de auditoría |
| SSRF en *crawl* y verificación de dominio | Defensas de la sección 22; solo `https`; sin localhost, redes privadas ni endpoints de metadatos; límite de redirecciones |
| Manifiestos enormes o spam | Límites de tamaño, rate limit por publisher y por IP, cuotas por entidad |
| Rollback o equivocación | `sequence` monótono con restricción en base de datos |
| Manipulación del historial | Bitácora append-only encadenada y checkpoints firmados |
| Vista dividida entre registros | Comparación de checkpoints y suspensión del par |
| Fuga de datos privados | Sin datos personales en manifiestos (11.4); filtrado por visibilidad |
| Claves comprometidas | `key.revoked` con prioridad en la federación; sticky `pq_required` |

### B.14 Observabilidad

-   Métricas: publicaciones, verificaciones fallidas por código, latencia de resolución, retraso de federación por par, manifiestos próximos a vencer.
-   Captura de errores con `rdd-catch` y trazas con `tracing`.
-   Cada fallo de verificación guarda el código NCP y el digest, nunca el contenido sensible.

### B.15 Conformidad del registro

Se añade el perfil de conformidad **`C2-REGISTRY`** (sección 23). La suite, en `conformance/registry/`, cubre:

-   Publicación idempotente por digest y rechazo de `sequence` repetido o menor.
-   Verificación de firmas con los vectores de A.16.
-   Vencimiento automático y salida del índice.
-   Resolución con evidencia completa y `ETag` por digest.
-   Búsqueda con filtros y ocultamiento de entidades no listadas.
-   Federación: continuidad de la cadena de hashes, checkpoint inválido, par con vista dividida, revocación con prioridad.
-   Colisión de identificadores entre registros (no se fusionan).
-   Aislamiento de espacios privados frente a un registro público.
-   Interoperabilidad: dos registros de pilas distintas se siguen mutuamente (criterio 2 y 3 de la sección 27).

### B.16 Asuntos abiertos

-   Ratificación del modelo de identificadores y de la ventana de disputa (B.4).
-   Formato definitivo del checkpoint y soporte opcional de pruebas de inclusión estilo Merkle.
-   Mecanismo de descubrimiento de pares y de intercambio inicial de claves entre registros.
-   Política de suspensión y apelación entre operadores.
-   Protocolo de consulta con filtrado por pertenencia en registros privados federados.
-   Límites definitivos de tamaño, cuotas y *rate limits*.
-   Modelo de costos y sostenibilidad de un registro público.

------------------------------------------------------------------------

**NEXORA --- Commerce without borders.**\
**One protocol. Every business. Every market.**
