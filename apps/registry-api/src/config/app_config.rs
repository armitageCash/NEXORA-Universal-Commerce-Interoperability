//! Configuración de la aplicación leída del entorno.

use std::env;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub addr: String,
    pub registry_id: String,
    pub visibility: Visibility,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let visibility = match env::var("REGISTRY_VISIBILITY").as_deref() {
            Ok("private") => Visibility::Private,
            _ => Visibility::Public,
        };
        Self {
            addr: env::var("REGISTRY_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string()),
            registry_id: env::var("REGISTRY_ID").unwrap_or_else(|_| "localhost".to_string()),
            visibility,
        }
    }
}
