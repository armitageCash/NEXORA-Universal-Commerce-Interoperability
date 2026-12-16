//! Casos de uso de `tasks` (§5.1, RA-002).
//!
//! Coordina operaciones de dominio y expone una API independiente de HTTP.

use rdd::prelude::*;
use uuid::Uuid;

use crate::modules::tasks::domain::TaskRepository;
use crate::modules::tasks::domain::{Task, TaskError};

/// Orquesta los casos de uso; las invariantes pertenecen al agregado.
///
/// Sin tipo por defecto: nombrar el adaptador aquí violaría RA-002. Quien lo fija
/// es la raíz de composición del módulo con el alias `TasksService` (§14.2).
pub struct TasksUseCases<R: TaskRepository> {
    repo: R,
}

impl<R: TaskRepository> TasksUseCases<R> {
    /// Constructor sobre cualquier implementación del puerto del dominio.
    pub fn with_repository(repo: R) -> Self {
        Self { repo }
    }

    pub async fn list(&self, q: Option<String>, done: Option<bool>) -> Result<Vec<Task>> {
        Ok(self
            .repo
            .list()
            .await?
            .into_iter()
            .filter(|row| match &q {
                Some(text) => row.title.contains(text.as_str()),
                None => true,
            })
            .filter(|row| done.is_none_or(|done| row.done == done))
            .collect())
    }

    pub async fn get(&self, id: Uuid) -> Result<Task> {
        self.repo.get(id).await
    }

    pub async fn create(&self, title: String, done: Option<bool>) -> Result<Task> {
        let item = Task::new(title, done.unwrap_or(false)).map_err(domain_error)?;
        self.repo.save(&item).await?;
        Ok(item)
    }

    pub async fn update(
        &self,
        id: Uuid,
        title: Option<String>,
        done: Option<bool>,
    ) -> Result<Task> {
        let mut current = self.repo.get(id).await?;
        current.update(title, done).map_err(domain_error)?;
        self.repo.save(&current).await?;
        Ok(current)
    }

    pub async fn remove(&self, id: Uuid) -> Result<()> {
        self.repo.remove(id).await
    }
}

fn domain_error(error: TaskError) -> Error {
    match error {
        TaskError::EmptyTitle => Error::bad_request("el título no puede estar vacío"),
        TaskError::TitleTooLong { max } => {
            Error::invalid(format!("el título no puede pasar de {max} caracteres"))
        }
    }
}
