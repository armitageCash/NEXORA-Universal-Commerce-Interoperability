<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0000 — Visión, principios y arquitectura

| | |
|---|---|
| **Categoría** | Informational |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | — |
| **Origen** | Documento fundacional: §1, §2, §3, §4, §5 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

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
