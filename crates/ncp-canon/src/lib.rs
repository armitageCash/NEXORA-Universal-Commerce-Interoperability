//! Canonicalización de objetos firmados (Anexo A.4).
//!
//! Pendiente de implementar: JCS (RFC 8785) y el perfil `NCP-YAML-1`.
//! Este crate fija hoy el contrato y los límites; la implementación debe pasar
//! los vectores de `conformance/signatures/`.

use ncp_core::error::ErrorCode;

/// Mayor entero representable sin pérdida (I-JSON, RFC 7493): 2^53 − 1.
pub const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;
/// Tamaño máximo propuesto de un objeto firmado (Anexo A.10.1, paso 1).
pub const MAX_OBJECT_BYTES: usize = 1024 * 1024;
/// Máximo de entradas en `signatures` (Anexo A.5).
pub const MAX_SIGNATURES: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonError {
    pub code: ErrorCode,
    pub detail: String,
}

impl core::fmt::Display for CanonError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for CanonError {}

/// `payload = JCS(objeto − signatures)`.
pub trait Canonicalizer {
    /// Recibe JSON (ya validado como I-JSON) y devuelve la forma canónica.
    fn canonicalize(&self, json: &[u8]) -> Result<Vec<u8>, CanonError>;
}

/// Conversión YAML → JSON con el perfil `NCP-YAML-1` (YAML 1.2, sin anchors ni tags).
pub trait YamlProfile {
    fn to_json(&self, yaml: &[u8]) -> Result<Vec<u8>, CanonError>;
}

/// Primer control de A.10.1: límite de tamaño.
pub fn check_size(input: &[u8]) -> Result<(), CanonError> {
    if input.len() > MAX_OBJECT_BYTES {
        return Err(CanonError {
            code: ErrorCode::LimitExceeded,
            detail: format!(
                "{} bytes exceden el máximo de {}",
                input.len(),
                MAX_OBJECT_BYTES
            ),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_limit() {
        assert!(check_size(&vec![0u8; MAX_OBJECT_BYTES]).is_ok());
        let e = check_size(&vec![0u8; MAX_OBJECT_BYTES + 1]).unwrap_err();
        assert_eq!(e.code, ErrorCode::LimitExceeded);
    }
}
