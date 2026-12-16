# Ejemplos

Datos **ficticios** para documentación y pruebas de esquema.

-   Las firmas y las claves públicas son marcadores (`PLACEHOLDER_…`): **no verifican**. Los vectores reales de Ed25519 y ML-DSA-65 irán en `conformance/signatures/`.
-   `registry/change-feed.json` usa hashes reales: coinciden con los que produce el trigger de la migración `0005` y con la prueba `rust_matches_sql_trigger` de `registry-api`.
-   `make schemas` valida cada ejemplo contra su esquema y comprueba que casos inválidos conocidos se rechacen.
