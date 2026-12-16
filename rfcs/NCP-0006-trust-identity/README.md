<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0006 — Trust & Identity

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001, NCP-0013 |
| **Origen** | Documento fundacional: §14, §22 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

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
