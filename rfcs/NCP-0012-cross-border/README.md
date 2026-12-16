<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0012 — Cross-border Commerce

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001, NCP-0007 |
| **Origen** | Documento fundacional: §20 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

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
