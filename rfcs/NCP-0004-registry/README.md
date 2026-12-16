<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# NCP-0004 — Registry & Federated Discovery

| | |
|---|---|
| **Categoría** | Standards Track |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | 2026-12-13 |
| **Depende de** | NCP-0003, NCP-0006, NCP-0013 |
| **Origen** | Documento fundacional: §12, Anexo B |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (`spec/`).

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
