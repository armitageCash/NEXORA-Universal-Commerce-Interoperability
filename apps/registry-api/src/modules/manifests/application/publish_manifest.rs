//! Publicar un manifiesto firmado (Anexo B.7).
//!
//! Orquesta los puertos; las reglas viven en `domain/` y en `ncp-verify`. La persistencia
//! atómica (versión, índice, bitácora, atestación) es responsabilidad de `ManifestsRepository::save`.

use ncp_core::{error::ErrorCode, ids::EntityId};
use ncp_verify::{StickyState, check_sticky};

use crate::modules::manifests::domain::{
    manifest_version::{ManifestError, ManifestVersion},
    ports::{EntityPolicyPort, ManifestVerifier, ManifestsRepoError, ManifestsRepository},
};

#[derive(Debug, PartialEq, Eq)]
pub enum PublishError {
    EntityNotFound,
    /// Código NCP del verificador o de las reglas de downgrade, rollback y vigencia.
    Rejected(ErrorCode),
    InvalidManifest(ManifestError),
    Repo(String),
}

#[derive(Debug)]
pub enum PublishOutcome {
    /// El mismo digest ya estaba publicado: publicación idempotente.
    AlreadyPublished(ManifestVersion),
    Published {
        version: ManifestVersion,
        listed: bool,
    },
}

pub struct PublishManifest<R, V, P> {
    pub manifests: R,
    pub verifier: V,
    pub policies: P,
}

impl<R: ManifestsRepository, V: ManifestVerifier, P: EntityPolicyPort> PublishManifest<R, V, P> {
    pub async fn execute(
        &self,
        entity: &EntityId,
        raw: &[u8],
        now: i64,
    ) -> Result<PublishOutcome, PublishError> {
        // 1. La entidad debe existir; de ahí salen la política sticky y el mínimo para listar.
        let policy = self
            .policies
            .policy_for(entity)
            .await
            .map_err(repo)?
            .ok_or(PublishError::EntityNotFound)?;

        // 2. Verificación criptográfica y de política del propio manifiesto (Anexo A.10.1).
        let verified = self
            .verifier
            .verify(entity, raw)
            .await
            .map_err(PublishError::Rejected)?;

        // 3. Idempotencia por digest.
        if let Some(existing) = self
            .manifests
            .find_by_digest(entity, &verified.digest)
            .await
            .map_err(repo)?
        {
            return Ok(PublishOutcome::AlreadyPublished(existing));
        }

        // 4. Downgrade (sticky PQC) y rollback / equivocación (Anexo A.11).
        let last = self.manifests.latest_sequence(entity).await.map_err(repo)?;
        let sticky = StickyState {
            pq_required: policy.pq_required,
            last_sequence: last,
        };
        check_sticky(&sticky, verified.profile, verified.sequence, true)
            .map_err(PublishError::Rejected)?;

        // 5. Vigencia.
        if verified.expires_at <= now {
            return Err(PublishError::Rejected(ErrorCode::SigStale));
        }
        let pq = verified
            .signatures
            .iter()
            .filter(|s| s.alg.is_post_quantum())
            .count();
        let version = ManifestVersion::new(
            entity.clone(),
            verified.sequence,
            verified.digest,
            verified.issued_at,
            verified.expires_at,
            verified.profile,
            pq,
            verified.achieved_trust,
        )
        .map_err(PublishError::InvalidManifest)?;

        // 6. ¿Alcanza el nivel mínimo para listarse?
        let listed = version.trust_level >= policy.min_trust_to_list;

        // 7. Persistencia atómica.
        self.manifests.save(&version, listed).await.map_err(repo)?;
        Ok(PublishOutcome::Published { version, listed })
    }
}

fn repo(e: ManifestsRepoError) -> PublishError {
    match e {
        ManifestsRepoError::Unavailable(m) => PublishError::Repo(m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::manifests::domain::{
        manifest_version::Digest,
        ports::{EntityPolicy, VerifiedManifest, VerifiedSignature},
    };
    use crate::modules::testing::block_on;
    use ncp_core::{
        algorithm::Algorithm,
        ids::KeyId,
        trust::{SignatureProfile, TrustLevel},
    };
    use std::sync::Mutex;

    const NOW: i64 = 1_800_000_000;

    fn eid() -> EntityId {
        EntityId::parse("ncp:entity:co:business:hotel-caribe").unwrap()
    }
    fn dg(c: char) -> Digest {
        Digest::parse(&format!("sha256:{}", c.to_string().repeat(64))).unwrap()
    }
    fn kid(c: char) -> KeyId {
        KeyId::parse(&format!("ncp:key:sha256:{}", c.to_string().repeat(43))).unwrap()
    }

    #[derive(Default)]
    struct Repo {
        saved: Mutex<Vec<(ManifestVersion, bool)>>,
    }
    impl ManifestsRepository for Repo {
        async fn latest_sequence(&self, _: &EntityId) -> Result<Option<u64>, ManifestsRepoError> {
            Ok(self
                .saved
                .lock()
                .unwrap()
                .iter()
                .map(|(v, _)| v.sequence)
                .max())
        }
        async fn find_by_digest(
            &self,
            _: &EntityId,
            d: &Digest,
        ) -> Result<Option<ManifestVersion>, ManifestsRepoError> {
            Ok(self
                .saved
                .lock()
                .unwrap()
                .iter()
                .find(|(v, _)| &v.digest == d)
                .map(|(v, _)| v.clone()))
        }
        async fn save(&self, v: &ManifestVersion, listed: bool) -> Result<(), ManifestsRepoError> {
            self.saved.lock().unwrap().push((v.clone(), listed));
            Ok(())
        }
    }

    struct Verifier(Result<VerifiedManifest, ErrorCode>);
    impl ManifestVerifier for Verifier {
        async fn verify(&self, _: &EntityId, _: &[u8]) -> Result<VerifiedManifest, ErrorCode> {
            self.0.clone()
        }
    }

    struct Policies(Option<EntityPolicy>);
    impl EntityPolicyPort for Policies {
        async fn policy_for(
            &self,
            _: &EntityId,
        ) -> Result<Option<EntityPolicy>, ManifestsRepoError> {
            Ok(self.0)
        }
    }

    fn verified(
        seq: u64,
        digest: char,
        profile: SignatureProfile,
        trust: TrustLevel,
    ) -> VerifiedManifest {
        let mut sigs = vec![VerifiedSignature {
            kid: kid('A'),
            alg: Algorithm::Ed25519,
        }];
        if profile.min_pq() > 0 {
            sigs.push(VerifiedSignature {
                kid: kid('B'),
                alg: Algorithm::MlDsa65,
            });
        }
        VerifiedManifest {
            sequence: seq,
            digest: dg(digest),
            issued_at: NOW - 100,
            expires_at: NOW + 86_400,
            profile,
            signatures: sigs,
            achieved_trust: trust,
        }
    }

    fn policy(pq: bool, min: TrustLevel) -> Option<EntityPolicy> {
        Some(EntityPolicy {
            pq_required: pq,
            min_trust_to_list: min,
        })
    }

    fn uc(
        v: Result<VerifiedManifest, ErrorCode>,
        p: Option<EntityPolicy>,
    ) -> PublishManifest<Repo, Verifier, Policies> {
        PublishManifest {
            manifests: Repo::default(),
            verifier: Verifier(v),
            policies: Policies(p),
        }
    }

    #[test]
    fn publishes_and_lists_when_trust_is_enough() {
        let u = uc(
            Ok(verified(1, 'a', SignatureProfile::SigH1, TrustLevel::T1)),
            policy(false, TrustLevel::T1),
        );
        match block_on(u.execute(&eid(), b"{}", NOW)).unwrap() {
            PublishOutcome::Published { version, listed } => {
                assert!(listed);
                assert_eq!(version.pq_signatures, 1);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn publishes_but_does_not_list_below_minimum() {
        let u = uc(
            Ok(verified(1, 'a', SignatureProfile::SigC1, TrustLevel::T0)),
            policy(false, TrustLevel::T1),
        );
        match block_on(u.execute(&eid(), b"{}", NOW)).unwrap() {
            PublishOutcome::Published { listed, .. } => assert!(!listed),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn same_digest_is_idempotent() {
        let u = uc(
            Ok(verified(1, 'a', SignatureProfile::SigC1, TrustLevel::T1)),
            policy(false, TrustLevel::T0),
        );
        block_on(u.execute(&eid(), b"{}", NOW)).unwrap();
        assert!(matches!(
            block_on(u.execute(&eid(), b"{}", NOW)).unwrap(),
            PublishOutcome::AlreadyPublished(_)
        ));
        assert_eq!(u.manifests.saved.lock().unwrap().len(), 1);
    }

    #[test]
    fn rollback_and_equivocation_are_rejected() {
        let u = uc(
            Ok(verified(2, 'a', SignatureProfile::SigC1, TrustLevel::T1)),
            policy(false, TrustLevel::T0),
        );
        block_on(u.execute(&eid(), b"{}", NOW)).unwrap();
        let lower = PublishManifest {
            manifests: Repo {
                saved: Mutex::new(u.manifests.saved.lock().unwrap().clone()),
            },
            verifier: Verifier(Ok(verified(
                1,
                'b',
                SignatureProfile::SigC1,
                TrustLevel::T1,
            ))),
            policies: Policies(policy(false, TrustLevel::T0)),
        };
        assert_eq!(
            block_on(lower.execute(&eid(), b"{}", NOW)).unwrap_err(),
            PublishError::Rejected(ErrorCode::SigRollback)
        );
        let same_seq = PublishManifest {
            manifests: Repo {
                saved: Mutex::new(u.manifests.saved.lock().unwrap().clone()),
            },
            verifier: Verifier(Ok(verified(
                2,
                'c',
                SignatureProfile::SigC1,
                TrustLevel::T1,
            ))),
            policies: Policies(policy(false, TrustLevel::T0)),
        };
        assert_eq!(
            block_on(same_seq.execute(&eid(), b"{}", NOW)).unwrap_err(),
            PublishError::Rejected(ErrorCode::SigRollback)
        );
    }

    #[test]
    fn sticky_pq_rejects_classical_only() {
        let u = uc(
            Ok(verified(1, 'a', SignatureProfile::SigC1, TrustLevel::T1)),
            policy(true, TrustLevel::T0),
        );
        assert_eq!(
            block_on(u.execute(&eid(), b"{}", NOW)).unwrap_err(),
            PublishError::Rejected(ErrorCode::SigDowngrade)
        );
        assert!(u.manifests.saved.lock().unwrap().is_empty());
    }

    #[test]
    fn verifier_errors_propagate_and_nothing_is_saved() {
        let u = uc(Err(ErrorCode::SigInvalid), policy(false, TrustLevel::T0));
        assert_eq!(
            block_on(u.execute(&eid(), b"{}", NOW)).unwrap_err(),
            PublishError::Rejected(ErrorCode::SigInvalid)
        );
        assert!(u.manifests.saved.lock().unwrap().is_empty());
    }

    #[test]
    fn expired_manifest_is_stale() {
        let mut v = verified(1, 'a', SignatureProfile::SigC1, TrustLevel::T1);
        v.expires_at = NOW - 1;
        let u = uc(Ok(v), policy(false, TrustLevel::T0));
        assert_eq!(
            block_on(u.execute(&eid(), b"{}", NOW)).unwrap_err(),
            PublishError::Rejected(ErrorCode::SigStale)
        );
    }

    #[test]
    fn unknown_entity() {
        let u = uc(
            Ok(verified(1, 'a', SignatureProfile::SigC1, TrustLevel::T1)),
            None,
        );
        assert_eq!(
            block_on(u.execute(&eid(), b"{}", NOW)).unwrap_err(),
            PublishError::EntityNotFound
        );
    }
}
