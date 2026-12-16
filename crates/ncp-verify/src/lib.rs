//! Verificación de firmas (Anexo A.10). Contiene las reglas puras del algoritmo normativo
//! (ventanas de validez de claves, parámetros prohibidos, evaluación de política y
//! protección contra downgrade). El parseo JSON/JCS y la criptografía se inyectan.

use ncp_core::{
    algorithm::Algorithm,
    error::ErrorCode,
    ids::KeyId,
    trust::{SignatureProfile, TrustLevel},
};

pub const DEFAULT_SKEW_SECS: i64 = 300;

/// Parámetros de cabecera JWS que NCP prohíbe (Anexo A.5).
pub const PROHIBITED_HEADER_PARAMS: [&str; 7] = ["jwk", "jku", "x5u", "x5c", "x5t", "zip", "b64"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStatus {
    Pending,
    Active,
    Retired,
    Revoked,
}

/// Ventana de validez de una clave (Anexo A.8.2). Tiempos en segundos Unix.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyWindow {
    pub not_before: Option<i64>,
    pub not_after: Option<i64>,
    pub retired_at: Option<i64>,
    pub revoked_at: Option<i64>,
    pub compromised_since: Option<i64>,
}

/// A.10.1 paso 5: rechaza parámetros prohibidos y `crit` no entendido.
pub fn check_header_params(
    names: &[&str],
    crit: &[&str],
    understood: &[&str],
) -> Result<(), ErrorCode> {
    if names.iter().any(|n| PROHIBITED_HEADER_PARAMS.contains(n)) {
        return Err(ErrorCode::SigMalformed);
    }
    if crit.iter().any(|c| !understood.contains(c)) {
        return Err(ErrorCode::SigMalformed);
    }
    for required in ["alg", "kid", "typ", "iat"] {
        if !names.contains(&required) {
            return Err(ErrorCode::SigMalformed);
        }
    }
    Ok(())
}

/// A.10.1 paso 5: `alg` debe estar en la allowlist del verificador.
pub fn check_alg_allowed(
    alg: &str,
    allowlist: &[Algorithm],
    allow_experimental: bool,
) -> Result<Algorithm, ErrorCode> {
    let a = Algorithm::from_jose(alg).ok_or(ErrorCode::SigAlgUnsupported)?;
    use ncp_core::algorithm::Status::*;
    match a.status() {
        Prohibited | Reserved => return Err(ErrorCode::SigAlgForbidden),
        Experimental if !allow_experimental => return Err(ErrorCode::SigAlgForbidden),
        _ => {}
    }
    if allowlist.contains(&a) {
        Ok(a)
    } else {
        Err(ErrorCode::SigAlgForbidden)
    }
}

/// A.10.1 paso 6: ¿se puede usar la clave para una firma emitida en `iat`?
pub fn check_key_usable(
    status: KeyStatus,
    w: &KeyWindow,
    iat: i64,
    now: i64,
    skew: i64,
) -> Result<(), ErrorCode> {
    if iat > now + skew {
        return Err(ErrorCode::SigInvalid);
    }
    if w.not_before.is_some_and(|nb| iat < nb) || w.not_after.is_some_and(|na| iat > na) {
        return Err(ErrorCode::SigKeyExpired);
    }
    match status {
        KeyStatus::Pending => Err(ErrorCode::SigKeyUnknown),
        KeyStatus::Active => Ok(()),
        KeyStatus::Retired => match w.retired_at {
            Some(t) if iat <= t => Ok(()),
            _ => Err(ErrorCode::SigKeyExpired),
        },
        KeyStatus::Revoked => match w.compromised_since {
            Some(t) if iat < t => Ok(()),
            _ => Err(ErrorCode::SigKeyRevoked),
        },
    }
}

/// `exp` de la propia firma, si existe.
pub fn check_signature_exp(exp: Option<i64>, now: i64, skew: i64) -> Result<(), ErrorCode> {
    match exp {
        Some(e) if e <= now - skew => Err(ErrorCode::SigKeyExpired),
        _ => Ok(()),
    }
}

/// Una firma individual ya verificada criptográficamente.
#[derive(Clone, Debug)]
pub struct ValidSignature {
    pub kid: KeyId,
    pub alg: Algorithm,
}

/// A.10.1 paso 8: cada algoritmo requerido necesita una firma válida de claves **distintas**.
pub fn evaluate_policy(
    profile: SignatureProfile,
    min_pq: usize,
    valid: &[ValidSignature],
) -> Result<(), ErrorCode> {
    let mut kids: Vec<&str> = valid.iter().map(|v| v.kid.as_str()).collect();
    kids.sort_unstable();
    kids.dedup();
    if kids.len() != valid.len() {
        return Err(ErrorCode::SigPolicyUnsatisfied);
    }
    let algs: Vec<Algorithm> = valid.iter().map(|v| v.alg).collect();
    let pq = algs.iter().filter(|a| a.is_post_quantum()).count();
    if profile.satisfied_by(&algs) && pq >= min_pq.max(profile.min_pq()) {
        Ok(())
    } else {
        Err(ErrorCode::SigPolicyUnsatisfied)
    }
}

/// Estado *sticky* por entidad (Anexo A.11).
#[derive(Clone, Copy, Debug, Default)]
pub struct StickyState {
    pub pq_required: bool,
    pub last_sequence: Option<u64>,
}

/// A.11: downgrade y rollback. `digest_changed` indica si el digest difiere del ya visto.
pub fn check_sticky(
    state: &StickyState,
    profile: SignatureProfile,
    sequence: u64,
    digest_changed: bool,
) -> Result<(), ErrorCode> {
    if state.pq_required && profile.min_pq() == 0 {
        return Err(ErrorCode::SigDowngrade);
    }
    match state.last_sequence {
        Some(last) if sequence < last => Err(ErrorCode::SigRollback),
        Some(last) if sequence == last && digest_changed => Err(ErrorCode::SigRollback),
        _ => Ok(()),
    }
}

/// Resultado agregado (Anexo A.10.2), sin serialización.
#[derive(Clone, Debug)]
pub struct VerificationResult {
    pub verified: bool,
    pub effective_profile: SignatureProfile,
    pub pq_signatures_valid: usize,
    pub trust_level_supported: TrustLevel,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kid(c: char) -> KeyId {
        KeyId::parse(&format!("ncp:key:sha256:{}", c.to_string().repeat(43))).unwrap()
    }

    #[test]
    fn header_params() {
        let ok = ["alg", "kid", "typ", "iat"];
        assert_eq!(check_header_params(&ok, &[], &[]), Ok(()));
        assert_eq!(
            check_header_params(&["alg", "kid", "typ", "iat", "jwk"], &[], &[]),
            Err(ErrorCode::SigMalformed)
        );
        assert_eq!(
            check_header_params(&["alg", "kid", "typ"], &[], &[]),
            Err(ErrorCode::SigMalformed)
        );
        assert_eq!(
            check_header_params(&ok, &["ncp.sigset"], &[]),
            Err(ErrorCode::SigMalformed)
        );
        assert_eq!(
            check_header_params(&ok, &["ncp.sigset"], &["ncp.sigset"]),
            Ok(())
        );
    }

    #[test]
    fn alg_allowlist() {
        let allow = [Algorithm::Ed25519, Algorithm::MlDsa65];
        assert_eq!(
            check_alg_allowed("Ed25519", &allow, false),
            Ok(Algorithm::Ed25519)
        );
        assert_eq!(
            check_alg_allowed("none", &allow, false),
            Err(ErrorCode::SigAlgForbidden)
        );
        assert_eq!(
            check_alg_allowed("FN-DSA-512", &allow, false),
            Err(ErrorCode::SigAlgForbidden)
        );
        assert_eq!(
            check_alg_allowed("ES384", &allow, false),
            Err(ErrorCode::SigAlgForbidden),
            "no está en la allowlist"
        );
        assert_eq!(
            check_alg_allowed("XYZ", &allow, false),
            Err(ErrorCode::SigAlgUnsupported)
        );
        assert_eq!(
            check_alg_allowed("ML-DSA-65-Ed25519", &[Algorithm::MlDsa65Ed25519], false),
            Err(ErrorCode::SigAlgForbidden)
        );
        assert!(check_alg_allowed("ML-DSA-65-Ed25519", &[Algorithm::MlDsa65Ed25519], true).is_ok());
    }

    #[test]
    fn key_windows() {
        let now = 1_000_000;
        let w = KeyWindow {
            not_before: Some(100),
            not_after: Some(2_000_000),
            ..Default::default()
        };
        assert_eq!(
            check_key_usable(KeyStatus::Active, &w, now, now, 300),
            Ok(())
        );
        assert_eq!(
            check_key_usable(KeyStatus::Active, &w, now + 301, now, 300),
            Err(ErrorCode::SigInvalid)
        );
        assert_eq!(
            check_key_usable(KeyStatus::Active, &w, 50, now, 300),
            Err(ErrorCode::SigKeyExpired)
        );
        assert_eq!(
            check_key_usable(KeyStatus::Pending, &w, now, now, 300),
            Err(ErrorCode::SigKeyUnknown)
        );

        let retired = KeyWindow {
            retired_at: Some(500_000),
            ..w
        };
        assert_eq!(
            check_key_usable(KeyStatus::Retired, &retired, 400_000, now, 300),
            Ok(())
        );
        assert_eq!(
            check_key_usable(KeyStatus::Retired, &retired, 600_000, now, 300),
            Err(ErrorCode::SigKeyExpired)
        );

        let revoked = KeyWindow {
            revoked_at: Some(900_000),
            compromised_since: Some(800_000),
            ..w
        };
        assert_eq!(
            check_key_usable(KeyStatus::Revoked, &revoked, 700_000, now, 300),
            Ok(()),
            "firma previa al compromiso"
        );
        assert_eq!(
            check_key_usable(KeyStatus::Revoked, &revoked, 850_000, now, 300),
            Err(ErrorCode::SigKeyRevoked)
        );
        let unknown_since = KeyWindow {
            compromised_since: None,
            ..revoked
        };
        assert_eq!(
            check_key_usable(KeyStatus::Revoked, &unknown_since, 700_000, now, 300),
            Err(ErrorCode::SigKeyRevoked)
        );
    }

    #[test]
    fn signature_exp() {
        assert_eq!(check_signature_exp(None, 1000, 300), Ok(()));
        assert_eq!(check_signature_exp(Some(2000), 1000, 300), Ok(()));
        assert_eq!(
            check_signature_exp(Some(600), 1000, 300),
            Err(ErrorCode::SigKeyExpired)
        );
    }

    #[test]
    fn hybrid_policy_and_stripping() {
        let both = [
            ValidSignature {
                kid: kid('A'),
                alg: Algorithm::Ed25519,
            },
            ValidSignature {
                kid: kid('B'),
                alg: Algorithm::MlDsa65,
            },
        ];
        assert_eq!(evaluate_policy(SignatureProfile::SigH1, 1, &both), Ok(()));
        assert_eq!(
            evaluate_policy(SignatureProfile::SigH1, 1, &both[..1]),
            Err(ErrorCode::SigPolicyUnsatisfied),
            "pata PQC eliminada"
        );
        let same_key = [
            ValidSignature {
                kid: kid('A'),
                alg: Algorithm::Ed25519,
            },
            ValidSignature {
                kid: kid('A'),
                alg: Algorithm::MlDsa65,
            },
        ];
        assert_eq!(
            evaluate_policy(SignatureProfile::SigH1, 1, &same_key),
            Err(ErrorCode::SigPolicyUnsatisfied),
            "claves distintas"
        );
    }

    #[test]
    fn sticky_downgrade_and_rollback() {
        let st = StickyState {
            pq_required: true,
            last_sequence: Some(7),
        };
        assert_eq!(
            check_sticky(&st, SignatureProfile::SigC1, 8, true),
            Err(ErrorCode::SigDowngrade)
        );
        assert_eq!(
            check_sticky(&st, SignatureProfile::SigH1, 6, true),
            Err(ErrorCode::SigRollback)
        );
        assert_eq!(
            check_sticky(&st, SignatureProfile::SigH1, 7, true),
            Err(ErrorCode::SigRollback),
            "equivocación"
        );
        assert_eq!(
            check_sticky(&st, SignatureProfile::SigH1, 7, false),
            Ok(()),
            "mismo digest = idempotente"
        );
        assert_eq!(check_sticky(&st, SignatureProfile::SigH1, 8, true), Ok(()));
        assert_eq!(
            check_sticky(&StickyState::default(), SignatureProfile::SigC1, 1, true),
            Ok(())
        );
    }
}
