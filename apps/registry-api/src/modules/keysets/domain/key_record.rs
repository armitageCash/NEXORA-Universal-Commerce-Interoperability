//! Clave publicada en un key set y sus reglas de uso.

use ncp_core::{algorithm::Algorithm, error::ErrorCode, ids::KeyId};
use ncp_verify::{DEFAULT_SKEW_SECS, KeyStatus, KeyWindow, check_key_usable};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Manifest,
    Operation,
    Event,
    Attestation,
    Keyset,
}

impl Purpose {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "manifest" => Self::Manifest,
            "operation" => Self::Operation,
            "event" => Self::Event,
            "attestation" => Self::Attestation,
            "keyset" => Self::Keyset,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct KeyRecord {
    pub kid: KeyId,
    pub alg: Algorithm,
    pub purposes: Vec<Purpose>,
    pub status: KeyStatus,
    pub window: KeyWindow,
}

impl KeyRecord {
    /// ¿Vale esta clave para una firma de `purpose` con algoritmo declarado `header_alg` emitida en `iat`?
    /// Evita la confusión de algoritmo: el `alg` de la cabecera debe coincidir con el de la clave (A.11).
    pub fn usable_for(
        &self,
        purpose: Purpose,
        header_alg: Algorithm,
        iat: i64,
        now: i64,
    ) -> Result<(), ErrorCode> {
        if header_alg != self.alg {
            return Err(ErrorCode::SigAlgForbidden);
        }
        if !self.purposes.contains(&purpose) {
            return Err(ErrorCode::SigKeyUnknown);
        }
        check_key_usable(self.status, &self.window, iat, now, DEFAULT_SKEW_SECS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(status: KeyStatus) -> KeyRecord {
        KeyRecord {
            kid: KeyId::parse(&format!("ncp:key:sha256:{}", "A".repeat(43))).unwrap(),
            alg: Algorithm::Ed25519,
            purposes: vec![Purpose::Manifest],
            status,
            window: KeyWindow::default(),
        }
    }

    #[test]
    fn algorithm_confusion_is_rejected() {
        let k = rec(KeyStatus::Active);
        assert!(
            k.usable_for(Purpose::Manifest, Algorithm::Ed25519, 100, 100)
                .is_ok()
        );
        assert_eq!(
            k.usable_for(Purpose::Manifest, Algorithm::MlDsa65, 100, 100),
            Err(ErrorCode::SigAlgForbidden)
        );
    }

    #[test]
    fn purpose_is_enforced() {
        assert_eq!(
            rec(KeyStatus::Active).usable_for(Purpose::Event, Algorithm::Ed25519, 100, 100),
            Err(ErrorCode::SigKeyUnknown)
        );
    }

    #[test]
    fn revoked_key_rejected() {
        assert_eq!(
            rec(KeyStatus::Revoked).usable_for(Purpose::Manifest, Algorithm::Ed25519, 100, 100),
            Err(ErrorCode::SigKeyRevoked)
        );
    }

    #[test]
    fn purposes_parse() {
        assert_eq!(Purpose::parse("keyset"), Some(Purpose::Keyset));
        assert_eq!(Purpose::parse("other"), None);
    }
}
