//! Controller de `tasks` (§8.2, RA-003).
//!
//! Traduce HTTP a llamadas de aplicación y convierte el resultado del dominio
//! al DTO de respuesta. Usa el alias público del módulo, nunca el adaptador de
//! persistencia (§14.2).

use rdd::controller;
use rdd::prelude::*;
use uuid::Uuid;

use crate::modules::tasks::TasksService;
use crate::modules::tasks::presentation::dto::{
    CreateTaskDto, QueryTaskDto, TaskResponse, UpdateTaskDto,
};

pub struct TasksController;

#[controller("/tasks")]
impl TasksController {
    /// `GET /tasks` — lista, con filtro opcional por texto y estado.
    #[get("/")]
    async fn list(svc: TasksService, query: Query<QueryTaskDto>) -> Result<Vec<TaskResponse>> {
        let query = query.into_inner();
        Ok(svc
            .list(query.q, query.done)
            .await?
            .into_iter()
            .map(TaskResponse::from)
            .collect())
    }

    /// `GET /tasks/:id` — 404 en Problem Details si no existe (§10.3).
    #[get("/:id")]
    async fn get(svc: TasksService, id: Path<Uuid>) -> Result<TaskResponse> {
        svc.get(*id).await.map(TaskResponse::from)
    }

    /// `POST /tasks` — 201 con el recurso creado (RF-053).
    #[post("/", status = 201)]
    async fn create(svc: TasksService, body: Json<CreateTaskDto>) -> Result<TaskResponse> {
        let body = body.into_inner();
        svc.create(body.title, body.done)
            .await
            .map(TaskResponse::from)
    }

    /// `PUT /tasks/:id` — actualización parcial.
    #[put("/:id")]
    async fn update(
        svc: TasksService,
        id: Path<Uuid>,
        body: Json<UpdateTaskDto>,
    ) -> Result<TaskResponse> {
        let body = body.into_inner();
        svc.update(*id, body.title, body.done)
            .await
            .map(TaskResponse::from)
    }

    /// `DELETE /tasks/:id` — 204 sin cuerpo (RF-053).
    #[delete("/:id")]
    async fn remove(svc: TasksService, id: Path<Uuid>) -> Result<()> {
        svc.remove(*id).await
    }
}
