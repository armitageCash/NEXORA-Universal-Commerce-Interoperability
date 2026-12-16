//! Versión inmutable de un manifiesto firmado (Anexo B.3, B.7).

use ncp_core::{
    error::ErrorCode,
    ids::EntityId,
    trust::{SignatureProfile, TrustLevel},
};

/// Vigencia máxima propuesta de un manifiesto: 90 días (Anexo B.7, paso 5).
pub const MAX_VALIDITY_SECS: i64 = 90 * 24 * 3600;

/// `sha256:` + 64 hex en minúsculas (digest de `JCS(objeto − signatures)`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Digest(String);

impl Digest {
    pub fn parse(s: &str) -> Option<Self> {
        let hex = s.strip_prefix("sha256:")?;
        let ok = hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        ok.then(|| Self(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ManifestError {
    SequenceZero,
    ExpiresBeforeIssued,
    ValidityTooLong,
}

#[derive(Clone, Debug)]
pub struct ManifestVersion {
    pub entity: EntityId,
    pub sequence: u64,
    pub digest: Digest,
    pub issued_at: i64,
    pub expires_at: i64,
    pub profile: SignatureProfile,
    pub pq_signatures: usize,
    pub trust_level: TrustLevel,
}

impl ManifestVersion {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        entity: EntityId,
        sequence: u64,
        digest: Digest,
        issued_at: i64,
        expires_at: i64,
        profile: SignatureProfile,
        pq_signatures: usize,
        trust_level: TrustLevel,
    ) -> Result<Self, ManifestError> {
        if sequence == 0 {
            return Err(ManifestError::SequenceZero);
        }
        if expires_at <= issued_at {
            return Err(ManifestError::ExpiresBeforeIssued);
        }
        if expires_at - issued_at > MAX_VALIDITY_SECS {
            return Err(ManifestError::ValidityTooLong);
        }
        Ok(Self {
            entity,
            sequence,
            digest,
            issued_at,
            expires_at,
            profile,
            pq_signatures,
            trust_level,
        })
    }

    pub fn is_expired(&self, now: i64) -> bool {
        self.expires_at <= now
    }
}

/// Anti-rollback: `sequence` estrictamente creciente por entidad (Anexo A.11).
pub fn check_next_sequence(last: Option<u64>, new: u64) -> Result<(), ErrorCode> {
    match last {
        Some(l) if new <= l => Err(ErrorCode::SigRollback),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(c: char) -> Digest {
        Digest::parse(&format!("sha256:{}", c.to_string().repeat(64))).unwrap()
    }
    fn id() -> EntityId {
        EntityId::parse("ncp:entity:co:business:hotel-caribe").unwrap()
    }

    #[test]
    fn digest_format() {
        assert!(Digest::parse(&format!("sha256:{}", "a".repeat(64))).is_some());
        assert!(
            Digest::parse(&format!("sha256:{}", "A".repeat(64))).is_none(),
            "solo minúsculas"
        );
        assert!(Digest::parse(&format!("sha256:{}", "a".repeat(63))).is_none());
        assert!(Digest::parse("md5:abc").is_none());
    }

    #[test]
    fn validity_rules() {
        let mk = |seq, iss, exp| {
            ManifestVersion::new(
                id(),
                seq,
                d('a'),
                iss,
                exp,
                SignatureProfile::SigH1,
                1,
                TrustLevel::T1,
            )
        };
        assert!(mk(1, 0, 1000).is_ok());
        assert_eq!(mk(0, 0, 1000).unwrap_err(), ManifestError::SequenceZero);
        assert_eq!(
            mk(1, 1000, 1000).unwrap_err(),
            ManifestError::ExpiresBeforeIssued
        );
        assert_eq!(
            mk(1, 0, MAX_VALIDITY_SECS + 1).unwrap_err(),
            ManifestError::ValidityTooLong
        );
        assert!(mk(1, 0, MAX_VALIDITY_SECS).is_ok());
    }

    #[test]
    fn sequence_must_grow() {
        assert_eq!(check_next_sequence(None, 1), Ok(()));
        assert_eq!(check_next_sequence(Some(3), 4), Ok(()));
        assert_eq!(check_next_sequence(Some(3), 3), Err(ErrorCode::SigRollback));
        assert_eq!(check_next_sequence(Some(3), 2), Err(ErrorCode::SigRollback));
    }
}
