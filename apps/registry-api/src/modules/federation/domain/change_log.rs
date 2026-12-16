//! Bitácora encadenada. La fórmula del hash es parte del contrato de federación (Anexo B.8) y
//! debe coincidir con el trigger `registry.change_log_chain()` de la migración 0005.
//!
//! ```text
//! entry_hash = hex( SHA-256( prev_hash "|" seq "|" kind "|" ncp_id "|" ref_digest_or_empty ) )
//! ```

use sha2::{Digest as _, Sha256};

pub const GENESIS_PREV: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    EntityCreated,
    EntityUpdated,
    EntitySuspended,
    EntityWithdrawn,
    ManifestUpdated,
    ManifestExpired,
    KeysetUpdated,
    KeyRevoked,
}

impl ChangeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EntityCreated => "entity.created",
            Self::EntityUpdated => "entity.updated",
            Self::EntitySuspended => "entity.suspended",
            Self::EntityWithdrawn => "entity.withdrawn",
            Self::ManifestUpdated => "manifest.updated",
            Self::ManifestExpired => "manifest.expired",
            Self::KeysetUpdated => "keyset.updated",
            Self::KeyRevoked => "key.revoked",
        }
    }

    /// Las revocaciones se procesan primero (Anexo B.8, paso 7).
    pub fn is_priority(self) -> bool {
        matches!(
            self,
            Self::KeyRevoked | Self::EntitySuspended | Self::EntityWithdrawn
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeEntry {
    pub seq: u64,
    pub kind: ChangeKind,
    pub ncp_id: String,
    pub ref_digest: Option<String>,
    pub prev_hash: String,
    pub entry_hash: String,
}

pub fn compute_entry_hash(
    prev_hash: &str,
    seq: u64,
    kind: ChangeKind,
    ncp_id: &str,
    ref_digest: Option<&str>,
) -> String {
    let text = format!(
        "{prev_hash}|{seq}|{}|{ncp_id}|{}",
        kind.as_str(),
        ref_digest.unwrap_or("")
    );
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, PartialEq, Eq)]
pub enum ChainError {
    /// `seq` no estrictamente creciente en la posición indicada.
    NonMonotonic(usize),
    /// `prev_hash` no enlaza con la entrada anterior (o con el ancla).
    BrokenLink(usize),
    /// `entry_hash` no coincide con el recomputado: entrada alterada.
    BadHash(usize),
}

/// Verifica una ventana de la bitácora. `anchor` es el `entry_hash` de la última entrada ya
/// conocida (o `GENESIS_PREV` si se empieza desde el inicio).
pub fn verify_chain(entries: &[ChangeEntry], anchor: &str) -> Result<(), ChainError> {
    let mut prev = anchor.to_owned();
    let mut last_seq: Option<u64> = None;
    for (i, e) in entries.iter().enumerate() {
        if last_seq.is_some_and(|s| e.seq <= s) {
            return Err(ChainError::NonMonotonic(i));
        }
        if e.prev_hash != prev {
            return Err(ChainError::BrokenLink(i));
        }
        let want = compute_entry_hash(
            &e.prev_hash,
            e.seq,
            e.kind,
            &e.ncp_id,
            e.ref_digest.as_deref(),
        );
        if e.entry_hash != want {
            return Err(ChainError::BadHash(i));
        }
        prev = e.entry_hash.clone();
        last_seq = Some(e.seq);
    }
    Ok(())
}

/// Orden de procesamiento: revocaciones primero, conservando el orden relativo (partición estable).
pub fn prioritize(entries: &[ChangeEntry]) -> Vec<&ChangeEntry> {
    let (mut first, rest): (Vec<_>, Vec<_>) = entries.iter().partition(|e| e.kind.is_priority());
    first.extend(rest);
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "ncp:entity:co:business:hotel-caribe";

    /// Vectores generados por el trigger SQL de la migración 0005 sobre PostgreSQL 16.
    fn sql_vectors() -> Vec<ChangeEntry> {
        vec![
            ChangeEntry {
                seq: 1,
                kind: ChangeKind::ManifestUpdated,
                ncp_id: ID.into(),
                ref_digest: Some(format!("sha256:{}", "a".repeat(64))),
                prev_hash: GENESIS_PREV.into(),
                entry_hash: "8e85889cbe15b104d3503aae0aec4c99ebbf4e4c0c97f7eff772ffdd7a243ee0"
                    .into(),
            },
            ChangeEntry {
                seq: 2,
                kind: ChangeKind::KeyRevoked,
                ncp_id: ID.into(),
                ref_digest: None,
                prev_hash: "8e85889cbe15b104d3503aae0aec4c99ebbf4e4c0c97f7eff772ffdd7a243ee0"
                    .into(),
                entry_hash: "8317219d13c66f46c99a06b7fcca1e0626660a0a5c0e735ed3f6a701d4ef46f6"
                    .into(),
            },
        ]
    }

    #[test]
    fn rust_matches_sql_trigger() {
        assert_eq!(verify_chain(&sql_vectors(), GENESIS_PREV), Ok(()));
    }

    #[test]
    fn detects_tampering() {
        let mut v = sql_vectors();
        v[0].ncp_id = "ncp:entity:co:business:otro-hotel".into();
        assert_eq!(verify_chain(&v, GENESIS_PREV), Err(ChainError::BadHash(0)));
    }

    #[test]
    fn detects_broken_link_and_reordering() {
        let mut v = sql_vectors();
        v[1].prev_hash = GENESIS_PREV.into();
        assert_eq!(
            verify_chain(&v, GENESIS_PREV),
            Err(ChainError::BrokenLink(1))
        );
        let mut w = sql_vectors();
        w.swap(0, 1);
        assert!(verify_chain(&w, GENESIS_PREV).is_err());
        let mut x = sql_vectors();
        x[1].seq = 1;
        assert_eq!(
            verify_chain(&x, GENESIS_PREV),
            Err(ChainError::NonMonotonic(1))
        );
    }

    #[test]
    fn can_resume_from_an_anchor() {
        let v = sql_vectors();
        assert_eq!(verify_chain(&v[1..], &v[0].entry_hash), Ok(()));
        assert_eq!(
            verify_chain(&v[1..], GENESIS_PREV),
            Err(ChainError::BrokenLink(0))
        );
    }

    #[test]
    fn revocations_are_processed_first() {
        let v = sql_vectors();
        let order: Vec<_> = prioritize(&v).iter().map(|e| e.seq).collect();
        assert_eq!(order, vec![2, 1]);
    }
}
