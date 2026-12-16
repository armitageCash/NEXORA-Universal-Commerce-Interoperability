//! Registro de algoritmos de firma (Anexo A.6).
//!
//! El verificador decide qué acepta con su propia allowlist: este registro solo describe
//! cada algoritmo y su estado en NCP. Un identificador que no esté aquí es "no soportado".

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Classical,
    PostQuantum,
    Composite,
    /// MAC o "sin firma": nunca válidos para firmas verificables públicamente.
    NotASignature,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Required,
    Recommended,
    Should,
    Optional,
    Deprecated,
    Experimental,
    Reserved,
    Prohibited,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Algorithm {
    Ed25519,
    Es256,
    Es384,
    Ed448,
    Ps256,
    Rs256,
    MlDsa44,
    MlDsa65,
    MlDsa87,
    SlhDsaSha2_128s,
    SlhDsaSha2_192s,
    SlhDsaSha2_256s,
    SlhDsaSha2_128f,
    SlhDsaSha2_192f,
    SlhDsaSha2_256f,
    FnDsa512,
    FnDsa1024,
    MlDsa65Ed25519,
    MlDsa65Es256,
    MlDsa87Es384,
    Hs256,
    Hs384,
    Hs512,
    None,
}

/// Fila del registro. Longitudes en bytes; `None` = no aplica o es variable.
#[derive(Clone, Copy, Debug)]
pub struct Info {
    pub alg: Algorithm,
    pub jose: &'static str,
    pub family: Family,
    pub status: Status,
    pub public_key_len: Option<usize>,
    pub signature_len: Option<usize>,
}

const fn row(
    alg: Algorithm,
    jose: &'static str,
    family: Family,
    status: Status,
    public_key_len: Option<usize>,
    signature_len: Option<usize>,
) -> Info {
    Info {
        alg,
        jose,
        family,
        status,
        public_key_len,
        signature_len,
    }
}

use Algorithm as A;
use Family as F;
use Status as S;

pub const REGISTRY: [Info; 24] = [
    row(
        A::Ed25519,
        "Ed25519",
        F::Classical,
        S::Required,
        Some(32),
        Some(64),
    ),
    row(
        A::Es256,
        "ES256",
        F::Classical,
        S::Should,
        Some(64),
        Some(64),
    ),
    row(
        A::Es384,
        "ES384",
        F::Classical,
        S::Optional,
        Some(96),
        Some(96),
    ),
    row(
        A::Ed448,
        "Ed448",
        F::Classical,
        S::Optional,
        Some(57),
        Some(114),
    ),
    row(A::Ps256, "PS256", F::Classical, S::Optional, None, None),
    row(A::Rs256, "RS256", F::Classical, S::Deprecated, None, None),
    row(
        A::MlDsa44,
        "ML-DSA-44",
        F::PostQuantum,
        S::Optional,
        Some(1312),
        Some(2420),
    ),
    row(
        A::MlDsa65,
        "ML-DSA-65",
        F::PostQuantum,
        S::Required,
        Some(1952),
        Some(3309),
    ),
    row(
        A::MlDsa87,
        "ML-DSA-87",
        F::PostQuantum,
        S::Should,
        Some(2592),
        Some(4627),
    ),
    row(
        A::SlhDsaSha2_128s,
        "SLH-DSA-SHA2-128s",
        F::PostQuantum,
        S::Optional,
        Some(32),
        Some(7856),
    ),
    row(
        A::SlhDsaSha2_192s,
        "SLH-DSA-SHA2-192s",
        F::PostQuantum,
        S::Optional,
        Some(48),
        Some(16224),
    ),
    row(
        A::SlhDsaSha2_256s,
        "SLH-DSA-SHA2-256s",
        F::PostQuantum,
        S::Optional,
        Some(64),
        Some(29792),
    ),
    row(
        A::SlhDsaSha2_128f,
        "SLH-DSA-SHA2-128f",
        F::PostQuantum,
        S::Optional,
        Some(32),
        Some(17088),
    ),
    row(
        A::SlhDsaSha2_192f,
        "SLH-DSA-SHA2-192f",
        F::PostQuantum,
        S::Optional,
        Some(48),
        Some(35664),
    ),
    row(
        A::SlhDsaSha2_256f,
        "SLH-DSA-SHA2-256f",
        F::PostQuantum,
        S::Optional,
        Some(64),
        Some(49856),
    ),
    row(
        A::FnDsa512,
        "FN-DSA-512",
        F::PostQuantum,
        S::Reserved,
        Some(897),
        None,
    ),
    row(
        A::FnDsa1024,
        "FN-DSA-1024",
        F::PostQuantum,
        S::Reserved,
        Some(1793),
        None,
    ),
    row(
        A::MlDsa65Ed25519,
        "ML-DSA-65-Ed25519",
        F::Composite,
        S::Experimental,
        None,
        None,
    ),
    row(
        A::MlDsa65Es256,
        "ML-DSA-65-ES256",
        F::Composite,
        S::Experimental,
        None,
        None,
    ),
    row(
        A::MlDsa87Es384,
        "ML-DSA-87-ES384",
        F::Composite,
        S::Experimental,
        None,
        None,
    ),
    row(
        A::Hs256,
        "HS256",
        F::NotASignature,
        S::Prohibited,
        None,
        None,
    ),
    row(
        A::Hs384,
        "HS384",
        F::NotASignature,
        S::Prohibited,
        None,
        None,
    ),
    row(
        A::Hs512,
        "HS512",
        F::NotASignature,
        S::Prohibited,
        None,
        None,
    ),
    row(A::None, "none", F::NotASignature, S::Prohibited, None, None),
];

impl Algorithm {
    pub fn info(self) -> &'static Info {
        REGISTRY
            .iter()
            .find(|i| i.alg == self)
            .expect("todo algoritmo está en REGISTRY")
    }

    /// Identificador JOSE exacto (distingue mayúsculas, como en el registro IANA).
    pub fn from_jose(name: &str) -> Option<Self> {
        REGISTRY.iter().find(|i| i.jose == name).map(|i| i.alg)
    }

    pub fn jose_name(self) -> &'static str {
        self.info().jose
    }

    pub fn family(self) -> Family {
        self.info().family
    }

    pub fn status(self) -> Status {
        self.info().status
    }

    /// ¿Resiste a un computador cuántico? (los compuestos cuentan: incluyen un componente PQC)
    pub fn is_post_quantum(self) -> bool {
        matches!(self.family(), Family::PostQuantum | Family::Composite)
    }

    /// Un verificador por defecto solo acepta estados utilizables. `Experimental` exige
    /// habilitación explícita; `Reserved` y `Prohibited` nunca.
    pub fn accepted_by_default(self) -> bool {
        matches!(
            self.status(),
            Status::Required
                | Status::Recommended
                | Status::Should
                | Status::Optional
                | Status::Deprecated
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registry_covers_every_variant_once() {
        let names: HashSet<_> = REGISTRY.iter().map(|i| i.jose).collect();
        assert_eq!(names.len(), REGISTRY.len(), "nombres JOSE duplicados");
        let algs: HashSet<_> = REGISTRY.iter().map(|i| i.alg).collect();
        assert_eq!(algs.len(), REGISTRY.len(), "variantes duplicadas");
    }

    #[test]
    fn jose_roundtrip_is_case_sensitive() {
        for i in &REGISTRY {
            assert_eq!(Algorithm::from_jose(i.jose), Some(i.alg));
        }
        assert_eq!(Algorithm::from_jose("ed25519"), None);
        assert_eq!(Algorithm::from_jose("ML-DSA-99"), None);
    }

    #[test]
    fn required_baseline_is_ed25519_and_ml_dsa_65() {
        let req: Vec<_> = REGISTRY
            .iter()
            .filter(|i| i.status == Status::Required)
            .map(|i| i.jose)
            .collect();
        assert_eq!(req, ["Ed25519", "ML-DSA-65"]);
    }

    #[test]
    fn fips_204_sizes() {
        assert_eq!(Algorithm::MlDsa44.info().public_key_len, Some(1312));
        assert_eq!(Algorithm::MlDsa65.info().signature_len, Some(3309));
        assert_eq!(Algorithm::MlDsa87.info().signature_len, Some(4627));
    }

    #[test]
    fn never_accepted() {
        for a in [
            Algorithm::None,
            Algorithm::Hs256,
            Algorithm::FnDsa512,
            Algorithm::FnDsa1024,
        ] {
            assert!(!a.accepted_by_default(), "{a:?}");
        }
        assert!(
            !Algorithm::MlDsa65Ed25519.accepted_by_default(),
            "experimental requiere habilitación"
        );
    }

    #[test]
    fn pq_classification() {
        assert!(Algorithm::MlDsa65.is_post_quantum());
        assert!(Algorithm::MlDsa65Ed25519.is_post_quantum());
        assert!(!Algorithm::Ed25519.is_post_quantum());
    }
}
