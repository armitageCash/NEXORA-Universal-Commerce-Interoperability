//! Niveles de confianza T0–T4 (sección 14.1) y perfiles de firma `SIG-*` (Anexo A.7).

use crate::algorithm::Algorithm;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TrustLevel {
    T0,
    T1,
    T2,
    T3,
    T4,
}

impl TrustLevel {
    pub fn from_u8(n: u8) -> Option<Self> {
        Some(match n {
            0 => Self::T0,
            1 => Self::T1,
            2 => Self::T2,
            3 => Self::T3,
            4 => Self::T4,
            _ => return None,
        })
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignatureProfile {
    /// Ed25519.
    SigC1,
    /// Ed25519 + ML-DSA-65 (recomendado en la transición).
    SigH1,
    /// ML-DSA-65.
    SigP1,
    /// ES384 + ML-DSA-87.
    SigH2,
    /// ML-DSA-87 + SLH-DSA-SHA2-192s (anclas de larga vida).
    SigA1,
    /// Un algoritmo compuesto (experimental).
    SigX1,
}

impl SignatureProfile {
    pub const ALL: [SignatureProfile; 6] = [
        Self::SigC1,
        Self::SigH1,
        Self::SigP1,
        Self::SigH2,
        Self::SigA1,
        Self::SigX1,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::SigC1 => "SIG-C1",
            Self::SigH1 => "SIG-H1",
            Self::SigP1 => "SIG-P1",
            Self::SigH2 => "SIG-H2",
            Self::SigA1 => "SIG-A1",
            Self::SigX1 => "SIG-X1",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }

    /// Algoritmos que deben tener una firma válida. `SigX1` devuelve vacío (basta un compuesto).
    pub fn required_algs(self) -> &'static [Algorithm] {
        match self {
            Self::SigC1 => &[Algorithm::Ed25519],
            Self::SigH1 => &[Algorithm::Ed25519, Algorithm::MlDsa65],
            Self::SigP1 => &[Algorithm::MlDsa65],
            Self::SigH2 => &[Algorithm::Es384, Algorithm::MlDsa87],
            Self::SigA1 => &[Algorithm::MlDsa87, Algorithm::SlhDsaSha2_192s],
            Self::SigX1 => &[],
        }
    }

    /// Mínimo de firmas post-cuánticas que exige el perfil (`min_pq`).
    pub fn min_pq(self) -> usize {
        match self {
            Self::SigC1 => 0,
            Self::SigX1 => 1,
            p => p
                .required_algs()
                .iter()
                .filter(|a| a.is_post_quantum())
                .count(),
        }
    }

    /// ¿El conjunto de algoritmos con firma válida satisface el perfil?
    pub fn satisfied_by(self, valid: &[Algorithm]) -> bool {
        match self {
            Self::SigX1 => valid
                .iter()
                .any(|a| a.family() == crate::algorithm::Family::Composite),
            _ => self.required_algs().iter().all(|r| valid.contains(r)),
        }
    }
}

/// Perfil mínimo objetivo por nivel de confianza (Anexo A.7). Su exigibilidad se gradúa en A.14.
pub fn target_profile_for(level: TrustLevel) -> SignatureProfile {
    match level {
        TrustLevel::T0 | TrustLevel::T1 => SignatureProfile::SigC1,
        TrustLevel::T2 | TrustLevel::T3 => SignatureProfile::SigH1,
        TrustLevel::T4 => SignatureProfile::SigH2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_ids_roundtrip() {
        for p in SignatureProfile::ALL {
            assert_eq!(SignatureProfile::parse(p.id()), Some(p));
        }
        assert_eq!(SignatureProfile::parse("SIG-Z9"), None);
    }

    #[test]
    fn hybrid_requires_both_legs() {
        let p = SignatureProfile::SigH1;
        assert!(p.satisfied_by(&[Algorithm::Ed25519, Algorithm::MlDsa65]));
        assert!(
            !p.satisfied_by(&[Algorithm::Ed25519]),
            "stripping de la pata PQC"
        );
        assert!(!p.satisfied_by(&[Algorithm::MlDsa65]));
        assert_eq!(p.min_pq(), 1);
    }

    #[test]
    fn classical_profile_has_no_pq() {
        assert_eq!(SignatureProfile::SigC1.min_pq(), 0);
        assert!(
            !SignatureProfile::SigC1
                .required_algs()
                .iter()
                .any(|a| a.is_post_quantum())
        );
    }

    #[test]
    fn anchor_profile_mixes_lattice_and_hash_based() {
        let a = SignatureProfile::SigA1;
        assert_eq!(a.min_pq(), 2);
        assert!(a.satisfied_by(&[Algorithm::MlDsa87, Algorithm::SlhDsaSha2_192s]));
        assert!(!a.satisfied_by(&[Algorithm::MlDsa87]));
    }

    #[test]
    fn composite_profile_needs_any_composite() {
        assert!(SignatureProfile::SigX1.satisfied_by(&[Algorithm::MlDsa65Ed25519]));
        assert!(!SignatureProfile::SigX1.satisfied_by(&[Algorithm::Ed25519, Algorithm::MlDsa65]));
    }

    #[test]
    fn targets_by_trust_level() {
        assert_eq!(target_profile_for(TrustLevel::T1), SignatureProfile::SigC1);
        assert_eq!(target_profile_for(TrustLevel::T3), SignatureProfile::SigH1);
        assert_eq!(target_profile_for(TrustLevel::T4), SignatureProfile::SigH2);
        assert!(TrustLevel::T4 > TrustLevel::T2);
        assert_eq!(TrustLevel::from_u8(5), None);
    }
}
