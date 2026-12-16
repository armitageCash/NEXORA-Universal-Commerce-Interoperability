<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0013 — Signatures & Cryptographic Agility

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0003, NCP-0006 |
| **Origen** | Documento fundacional: Anexo A |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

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
