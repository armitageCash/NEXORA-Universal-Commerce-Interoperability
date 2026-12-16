//! Módulo `tasks` (≈ `tasks.module.ts`, §5).
//!
//! Raíz de composición: declara las cuatro capas, fija el adaptador concreto del
//! caso de uso y escribe las dos impls de DI que `#[service]` generará (§6.3).
//! Al no estar dentro de ninguna capa, es el único archivo del módulo que puede
//! nombrarlas a todas sin violar RA-001 a RA-003 (§17).

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

use rdd::module;
use rdd::prelude::*;

use self::application::tasks_use_cases::TasksUseCases;
use self::domain::Task;
use self::infrastructure::tasks_repository::TasksRepository;
use self::presentation::tasks_controller::TasksController;

/// El caso de uso con su adaptador real. La capa HTTP importa este alias en vez
/// del adaptador, que RA-003 le prohíbe (§14.2).
pub type TasksService = TasksUseCases<TasksRepository>;

impl FromContainer for TasksService {
    const NAME: &'static str = "TasksService";

    fn from_container(container: &Container) -> Result<Self> {
        let repo = container.resolve::<Repo<Task>>("TasksService", "repo")?;
        Ok(Self::with_repository(TasksRepository::new(repo)))
    }
}

impl FromRequest for TasksService {
    async fn from_request(ctx: &Ctx, _bind: Bind) -> Result<Self> {
        ctx.resolve::<Self>()
    }
}

/// El módulo listo para montar (§6.2).
///
/// `providers:` va vacío: `App::build()` registra el valor `Db` y `Repo<T>` lo lee
/// del contenedor (§12.1), así que no hay que declarar el repositorio como provider.
pub fn module() -> rdd::Module {
    module! {
        providers: [],
        controllers: [TasksController],
        middlewares: [],
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    /// Cada test recibe su propio backend: no hay estado global que compartir
    /// entre tests (RF-160). Aquí sí se puede nombrar el adaptador, porque este
    /// archivo es la raíz de composición y no una capa (§17).
    fn service() -> TasksService {
        let repo = Repo::<Task>::new(Arc::new(MemoryBackend::new()));
        TasksService::with_repository(TasksRepository::new(repo))
    }

    #[tokio::test]
    async fn creates_and_retrieves_an_item() {
        let svc = service();
        let created = svc.create("pan".to_owned(), None).await.unwrap();
        assert_eq!(svc.get(created.id).await.unwrap().title, "pan");
    }

    #[tokio::test]
    async fn rejects_empty_titles() {
        let err = service().create("  ".to_owned(), None).await.unwrap_err();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn filters_items() {
        let svc = service();
        svc.create("pan".to_owned(), None).await.unwrap();
        svc.create("café".to_owned(), Some(true)).await.unwrap();

        let found = svc.list(Some("ca".to_owned()), Some(true)).await.unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "café");
    }

    #[tokio::test]
    async fn updates_and_removes_an_item() {
        let svc = service();
        let created = svc.create("pan".to_owned(), None).await.unwrap();
        let updated = svc.update(created.id, None, Some(true)).await.unwrap();
        assert!(updated.done);
        assert_eq!(updated.title, "pan");

        svc.remove(created.id).await.unwrap();
        assert_eq!(
            svc.get(created.id).await.unwrap_err().status(),
            StatusCode::NOT_FOUND
        );
    }
}
