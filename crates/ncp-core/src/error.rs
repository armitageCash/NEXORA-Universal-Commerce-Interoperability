//! Códigos de error normalizados del protocolo (Anexo A.10.2 y Anexo B).

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    LimitExceeded,
    CanonError,
    SigMalformed,
    SigAlgUnsupported,
    SigAlgForbidden,
    SigKeyUnknown,
    SigKeyExpired,
    SigKeyRevoked,
    SigInvalid,
    SigPolicyUnsatisfied,
    SigDowngrade,
    SigStale,
    SigRollback,
    KeysetUnreachable,
    SlugReserved,
    Immutable,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 16] = [
        Self::LimitExceeded,
        Self::CanonError,
        Self::SigMalformed,
        Self::SigAlgUnsupported,
        Self::SigAlgForbidden,
        Self::SigKeyUnknown,
        Self::SigKeyExpired,
        Self::SigKeyRevoked,
        Self::SigInvalid,
        Self::SigPolicyUnsatisfied,
        Self::SigDowngrade,
        Self::SigStale,
        Self::SigRollback,
        Self::KeysetUnreachable,
        Self::SlugReserved,
        Self::Immutable,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LimitExceeded => "NCP_LIMIT_EXCEEDED",
            Self::CanonError => "NCP_CANON_ERROR",
            Self::SigMalformed => "NCP_SIG_MALFORMED",
            Self::SigAlgUnsupported => "NCP_SIG_ALG_UNSUPPORTED",
            Self::SigAlgForbidden => "NCP_SIG_ALG_FORBIDDEN",
            Self::SigKeyUnknown => "NCP_SIG_KEY_UNKNOWN",
            Self::SigKeyExpired => "NCP_SIG_KEY_EXPIRED",
            Self::SigKeyRevoked => "NCP_SIG_KEY_REVOKED",
            Self::SigInvalid => "NCP_SIG_INVALID",
            Self::SigPolicyUnsatisfied => "NCP_SIG_POLICY_UNSATISFIED",
            Self::SigDowngrade => "NCP_SIG_DOWNGRADE",
            Self::SigStale => "NCP_SIG_STALE",
            Self::SigRollback => "NCP_SIG_ROLLBACK",
            Self::KeysetUnreachable => "NCP_KEYSET_UNREACHABLE",
            Self::SlugReserved => "NCP_SLUG_RESERVED",
            Self::Immutable => "NCP_IMMUTABLE",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn codes_are_unique_and_namespaced() {
        let names: HashSet<_> = ErrorCode::ALL.iter().map(|c| c.as_str()).collect();
        assert_eq!(names.len(), ErrorCode::ALL.len());
        assert!(names.iter().all(|n| n.starts_with("NCP_")));
    }
}
