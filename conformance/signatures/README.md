# Vectores de firmas (pendiente)

Formato propuesto por caso (`<categoría>/<nombre>/`):

```text
input.json | input.yaml     objeto de entrada
keyset.json                 key set de la entidad
context.json                { "now": <unix>, "policy": {...}, "sticky": {...} }
expected.json               { "verified": true|false, "code": "NCP_..." | null, "digest": "sha256:..." }
```

Categorías: positivos, canonicalización, YAML, manipulación, política, claves, estado, límites e interoperabilidad (ver Anexo A.16). Los vectores de ML-DSA deben generarse con una implementación validada contra los ACVP de NIST.
