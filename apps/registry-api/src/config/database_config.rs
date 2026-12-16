//! Configuración de base de datos. La URL se lee de la variable indicada en `rdd.toml`
//! (`[database].url_env`, por defecto `DATABASE_URL`) y nunca se versiona.

use std::env;

/// Devuelve la URL o un mensaje que nombra la variable que falta (RF-014).
pub fn database_url() -> Result<String, String> {
    env::var("DATABASE_URL").map_err(|_| "falta la variable de entorno DATABASE_URL".to_string())
}

/// Un backend persistente no debe usar el pooler de Supabase en modo transacción (puerto 6543):
/// no admite sentencias preparadas ni bloqueos de sesión (adr/0002).
pub fn looks_like_transaction_pooler(url: &str) -> bool {
    url.contains("pooler.supabase.com:6543") || url.contains(".supabase.co:6543")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_transaction_pooler() {
        assert!(looks_like_transaction_pooler(
            "postgresql://u:p@aws-0-us-east-1.pooler.supabase.com:6543/postgres"
        ));
        assert!(!looks_like_transaction_pooler(
            "postgresql://u:p@aws-0-us-east-1.pooler.supabase.com:5432/postgres"
        ));
        assert!(!looks_like_transaction_pooler(
            "postgres://postgres:postgres@localhost:5432/nexora"
        ));
    }
}
