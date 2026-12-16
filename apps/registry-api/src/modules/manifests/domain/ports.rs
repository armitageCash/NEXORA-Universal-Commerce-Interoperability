//! Puertos del módulo de manifiestos.
//!
//! - `ManifestsRepository`: persistencia (la implementa `infrastructure/`).
//! - `ManifestVerifier`: ejecuta el algoritmo de Anexo A.10.1 (JCS + JWS + política).
//! - `EntityPolicyPort`: lo que este módulo necesita saber de la entidad, sin importar el módulo
//!   `entities` (RA-004).

use ncp_core::{
    algorithm::Algorithm,
    error::ErrorCode,
    ids::{EntityId, KeyId},
    trust::{SignatureProfile, TrustLevel},
};

use super::manifest_version::{Digest, ManifestVersion};

#[derive(Debug)]
pub enum ManifestsRepoError {
    Unavailable(String),
}

#[allow(async_fn_in_trait)]
pub trait ManifestsRepository {
    async fn latest_sequence(&self, entity: &EntityId) -> Result<Option<u64>, ManifestsRepoError>;
    async fn find_by_digest(
        &self,
        entity: &EntityId,
        digest: &Digest,
    ) -> Result<Option<ManifestVersion>, ManifestsRepoError>;
    /// Inserta la versión, marca la anterior como `superseded`, actualiza índice y bitácora,
    /// y guarda la atestación, todo en una transacción (Anexo B.7).
    async fn save(&self, version: &ManifestVersion, listed: bool)
    -> Result<(), ManifestsRepoError>;
}

/// Firma individual ya verificada por el verificador.
#[derive(Clone, Debug)]
pub struct VerifiedSignature {
    pub kid: KeyId,
    pub alg: Algorithm,
}

/// Resultado de verificar un manifiesto (Anexo A.10.2).
#[derive(Clone, Debug)]
pub struct VerifiedManifest {
    pub sequence: u64,
    pub digest: Digest,
    pub issued_at: i64,
    pub expires_at: i64,
    pub profile: SignatureProfile,
    pub signatures: Vec<VerifiedSignature>,
    pub achieved_trust: TrustLevel,
}

#[allow(async_fn_in_trait)]
pub trait ManifestVerifier {
    /// `raw` son los bytes del manifiesto (JSON o YAML). Devuelve el código NCP ante cualquier fallo.
    async fn verify(&self, entity: &EntityId, raw: &[u8]) -> Result<VerifiedManifest, ErrorCode>;
}

/// Política de la entidad y de la instancia relevante para publicar.
#[derive(Clone, Copy, Debug)]
pub struct EntityPolicy {
    pub pq_required: bool,
    pub min_trust_to_list: TrustLevel,
}

#[allow(async_fn_in_trait)]
pub trait EntityPolicyPort {
    async fn policy_for(
        &self,
        entity: &EntityId,
    ) -> Result<Option<EntityPolicy>, ManifestsRepoError>;
}
