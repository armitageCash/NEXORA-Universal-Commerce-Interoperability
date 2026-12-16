# Política de seguridad

## Reporte de vulnerabilidades
Reporte de forma privada y no abra un issue público. Use los avisos de seguridad del repositorio (*Security advisories*) o el contacto que se defina al publicar el proyecto: `TODO: security@<dominio>`.

Incluya versión, pasos para reproducir e impacto. Se acusa recibo y se coordina la divulgación.

## Alcance
-   Verificación de firmas y canonicalización (Anexo A).
-   Registry: publicación, federación, control de acceso y SSRF (Anexo B).
-   Migraciones y funciones SQL del esquema `registry`.

## Secretos
No suba claves privadas, `DATABASE_URL` ni tokens. Las claves de firma residen en KMS/HSM (Anexo A.9.3).
