# Conformidad

Suite de pruebas de interoperabilidad (sección 23 de la especificación).

| Directorio | Contenido | Estado |
|---|---|---|
| `registry/sql/smoke.sql` | Prueba de humo del esquema `registry` (restricciones, triggers, vencimiento, bitácora, RLS) | Implementada; corre en CI |
| `registry/` | Casos de `C2-REGISTRY` (Anexo B.15) sobre la API | Pendiente |
| `signatures/` | Vectores de canonicalización JCS, `NCP-YAML-1`, Ed25519, ML-DSA-65 y casos de manipulación (Anexo A.16) | Pendiente |

Los vectores deben ser **independientes de la implementación**: JSON/YAML de entrada, salida esperada y código de error NCP esperado. Dos implementaciones de pilas distintas deben producir el mismo resultado con los mismos archivos.
