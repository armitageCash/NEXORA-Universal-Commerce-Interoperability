//! Tipos y reglas compartidas del protocolo NCP (sin dependencias externas).
//!
//! - [`algorithm`]: registro de algoritmos de firma (Anexo A.6).
//! - [`trust`]: niveles T0–T4 y perfiles de firma `SIG-*` (Anexo A.7).
//! - [`ids`]: identificadores de entidad y de clave (Anexo B.4, A.8.1).
//! - [`error`]: códigos de error normalizados (Anexo A.10.2).

pub mod algorithm;
pub mod b64url;
pub mod error;
pub mod ids;
pub mod trust;
