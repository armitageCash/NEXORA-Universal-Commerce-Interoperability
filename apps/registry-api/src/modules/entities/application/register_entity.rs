//! Registrar una entidad (Anexo B.6, `POST /v1/entities`).
//!
//! Reserva el identificador y evalúa la similitud con slugs existentes. Una similitud alta no
//! bloquea: marca la solicitud para revisión humana (Anexo B.4, punto 5).

use ncp_core::ids::{EntityId, IdError};

use crate::modules::entities::domain::{
    entities_repository::{EntitiesRepoError, EntitiesRepository},
    entity::{Entity, EntityError},
};

pub const SIMILARITY_THRESHOLD: f32 = 0.6;

#[derive(Debug)]
pub enum RegisterError {
    InvalidId(IdError),
    InvalidEntity(EntityError),
    AlreadyRegistered,
    Repo(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegisterOutcome {
    Registered,
    /// Registrada, pero con slugs parecidos: requiere revisión antes de listarse.
    NeedsReview {
        similar: Vec<String>,
    },
}

pub struct RegisterEntity<R> {
    pub repo: R,
}

impl<R: EntitiesRepository> RegisterEntity<R> {
    pub async fn execute(&self, id: &str, name: &str) -> Result<RegisterOutcome, RegisterError> {
        let id = EntityId::parse(id).map_err(RegisterError::InvalidId)?;
        let entity = Entity::register(id.clone(), name).map_err(RegisterError::InvalidEntity)?;

        if self.repo.find(&id).await.map_err(map)?.is_some() {
            return Err(RegisterError::AlreadyRegistered);
        }
        let similar: Vec<String> = self
            .repo
            .similar_slugs(id.slug(), SIMILARITY_THRESHOLD)
            .await
            .map_err(map)?
            .into_iter()
            .filter(|s| s != id.slug())
            .collect();

        self.repo.insert(&entity).await.map_err(|e| match e {
            EntitiesRepoError::Conflict => RegisterError::AlreadyRegistered,
            other => map(other),
        })?;

        Ok(if similar.is_empty() {
            RegisterOutcome::Registered
        } else {
            RegisterOutcome::NeedsReview { similar }
        })
    }
}

fn map(e: EntitiesRepoError) -> RegisterError {
    match e {
        EntitiesRepoError::Conflict => RegisterError::AlreadyRegistered,
        EntitiesRepoError::Unavailable(m) => RegisterError::Repo(m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Fake {
        rows: Mutex<Vec<Entity>>,
        similar: Vec<String>,
    }

    impl EntitiesRepository for Fake {
        async fn find(&self, id: &EntityId) -> Result<Option<Entity>, EntitiesRepoError> {
            Ok(self
                .rows
                .lock()
                .unwrap()
                .iter()
                .find(|e| e.id() == id)
                .cloned())
        }
        async fn insert(&self, e: &Entity) -> Result<(), EntitiesRepoError> {
            self.rows.lock().unwrap().push(e.clone());
            Ok(())
        }
        async fn update(&self, _: &Entity) -> Result<(), EntitiesRepoError> {
            Ok(())
        }
        async fn similar_slugs(&self, _: &str, _: f32) -> Result<Vec<String>, EntitiesRepoError> {
            Ok(self.similar.clone())
        }
    }

    #[test]
    fn registers_and_rejects_duplicates() {
        let uc = RegisterEntity {
            repo: Fake::default(),
        };
        let r = crate::modules::testing::block_on(
            uc.execute("ncp:entity:co:business:hotel-caribe", "Hotel Caribe"),
        );
        assert_eq!(r.unwrap(), RegisterOutcome::Registered);
        let dup = crate::modules::testing::block_on(
            uc.execute("ncp:entity:co:business:hotel-caribe", "Otro"),
        );
        assert!(matches!(dup, Err(RegisterError::AlreadyRegistered)));
    }

    #[test]
    fn similar_slug_goes_to_review() {
        let uc = RegisterEntity {
            repo: Fake {
                similar: vec!["hotel-caribe".into()],
                ..Default::default()
            },
        };
        let r = crate::modules::testing::block_on(
            uc.execute("ncp:entity:co:business:hotel-carib3", "Hotel Carib3"),
        );
        assert_eq!(
            r.unwrap(),
            RegisterOutcome::NeedsReview {
                similar: vec!["hotel-caribe".into()]
            }
        );
    }

    #[test]
    fn invalid_id_and_name() {
        let uc = RegisterEntity {
            repo: Fake::default(),
        };
        assert!(matches!(
            crate::modules::testing::block_on(uc.execute("hotel", "X")),
            Err(RegisterError::InvalidId(_))
        ));
        assert!(matches!(
            crate::modules::testing::block_on(
                uc.execute("ncp:entity:co:business:hotel-caribe", " ")
            ),
            Err(RegisterError::InvalidEntity(EntityError::EmptyName))
        ));
    }
}
