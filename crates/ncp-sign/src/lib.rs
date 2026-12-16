//! Emisión de firmas (Anexo A.9). La emisión es **local** al titular de la clave: no existe
//! una capacidad de red `signature.sign` (Anexo A.2, principio 5).
//!
//! Este crate define el contrato (`KeyBackend`, `Signer`) y el cálculo del *signing input*.
//! Las implementaciones criptográficas (Ed25519, ML-DSA…) se añaden como backends.

use ncp_core::{algorithm::Algorithm, b64url, ids::KeyId, trust::SignatureProfile};

/// Elemento de `signatures[]`: JWS con payload separado (Anexo A.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureEntry {
    pub protected: String,
    pub signature: String,
}

/// Valores de `typ` que separan dominios (Anexo A.5).
pub mod typ {
    pub const MANIFEST: &str = "ncp-manifest+jws";
    pub const KEYSET: &str = "ncp-keyset+jws";
    pub const OPERATION: &str = "ncp-operation+jws";
    pub const EVENT: &str = "ncp-event+jws";
    pub const ATTESTATION: &str = "ncp-attestation+jws";
}

#[derive(Debug)]
pub enum SignError {
    NoActiveKey(Algorithm),
    Backend(String),
    /// La autoverificación posterior a firmar falló (Anexo A.9.2, paso 7).
    SelfCheckFailed,
}

impl core::fmt::Display for SignError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoActiveKey(a) => write!(f, "no hay clave activa para {}", a.jose_name()),
            Self::Backend(m) => write!(f, "fallo del backend de claves: {m}"),
            Self::SelfCheckFailed => f.write_str("la autoverificación de la firma falló"),
        }
    }
}

impl std::error::Error for SignError {}

/// Backend de claves (KMS/HSM o local). Nunca expone la clave privada.
pub trait KeyBackend {
    fn algorithm(&self) -> Algorithm;
    fn kid(&self) -> &KeyId;
    fn sign(&self, signing_input: &[u8]) -> Result<Vec<u8>, SignError>;
    fn verify(&self, signing_input: &[u8], signature: &[u8]) -> bool;
}

pub trait Signer {
    /// Firma `payload = JCS(objeto − signatures)` con todas las patas del perfil.
    fn sign(
        &self,
        typ: &str,
        payload: &[u8],
        profile: SignatureProfile,
        iat: i64,
    ) -> Result<Vec<SignatureEntry>, SignError>;
}

/// `ASCII(BASE64URL(protected)) || '.' || BASE64URL(payload)` (RFC 7515, payload separado).
pub fn signing_input(protected_b64: &str, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(protected_b64.len() + 1 + payload.len() * 4 / 3 + 4);
    v.extend_from_slice(protected_b64.as_bytes());
    v.push(b'.');
    v.extend_from_slice(b64url::encode(payload).as_bytes());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_input_shape() {
        let si = signing_input("eyJhbGciOiJFZDI1NTE5In0", b"{\"a\":1}");
        assert_eq!(
            String::from_utf8(si).unwrap(),
            "eyJhbGciOiJFZDI1NTE5In0.eyJhIjoxfQ"
        );
    }
}
