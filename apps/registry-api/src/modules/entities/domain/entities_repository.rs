//! Puerto de persistencia de entidades. Lo implementa `infrastructure/` sobre PostgreSQL.

use ncp_core::ids::EntityId;

use super::entity::Entity;

#[derive(Debug)]
pub enum EntitiesRepoError {
    /// Violación de unicidad (identificador ya registrado).
    Conflict,
    Unavailable(String),
}

#[allow(async_fn_in_trait)]
pub trait EntitiesRepository {
    async fn find(&self, id: &EntityId) -> Result<Option<Entity>, EntitiesRepoError>;
    async fn insert(&self, entity: &Entity) -> Result<(), EntitiesRepoError>;
    async fn update(&self, entity: &Entity) -> Result<(), EntitiesRepoError>;
    /// Slugs existentes con similitud ≥ `threshold` (anti-typosquatting, Anexo B.4).
    async fn similar_slugs(
        &self,
        slug: &str,
        threshold: f32,
    ) -> Result<Vec<String>, EntitiesRepoError>;
}
