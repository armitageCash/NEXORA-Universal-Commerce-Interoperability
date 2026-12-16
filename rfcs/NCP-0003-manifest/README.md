<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0003 — Manifest Specification

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0001, NCP-0002, NCP-0013 |
| **Origen** | Documento fundacional: §11 |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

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
