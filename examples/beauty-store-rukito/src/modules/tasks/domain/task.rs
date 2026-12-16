//! Agregado `Task` e invariantes del dominio (§7.1, §12.2).
//!
//! `Aggregate` y `Persist` se escriben a mano hasta que `#[aggregate]` exista
//! (RF-006); la macro las sustituirá sin tocar el resto del módulo. El agregado no
//! deriva `Deserialize` (RF-031): la entrada HTTP son los DTOs, no él.

use rdd::db::{Persist, Row, Value};
use rdd::domain::Aggregate;
use uuid::Uuid;

pub const MAX_TITLE_LEN: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskError {
    EmptyTitle,
    TitleTooLong { max: usize },
}

impl Task {
    /// Crea el agregado con un id nuevo, validando las invariantes.
    pub fn new(title: String, done: bool) -> Result<Self, TaskError> {
        Ok(Self {
            id: Uuid::new_v4(),
            title: validate_title(title)?,
            done,
        })
    }

    pub fn update(&mut self, title: Option<String>, done: Option<bool>) -> Result<(), TaskError> {
        if let Some(title) = title {
            self.title = validate_title(title)?;
        }
        if let Some(done) = done {
            self.done = done;
        }
        Ok(())
    }
}

impl Aggregate for Task {
    type Id = Uuid;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl Persist for Task {
    const TABLE: &'static str = "tasks";
    const COLUMNS: &'static [&'static str] = &["id", "title", "done"];

    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Uuid(self.id),
            Value::from(self.title.clone()),
            Value::Bool(self.done),
        ]
    }

    fn from_row(row: &Row) -> rdd::Result<Self> {
        // Por nombre y no por posición: el orden de `Row` no es contractual (§12.1).
        Ok(Self {
            id: row.value("id")?.as_uuid()?,
            title: row.value("title")?.as_text()?.to_owned(),
            done: row.value("done")?.as_bool()?,
        })
    }
}

fn validate_title(title: String) -> Result<String, TaskError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(TaskError::EmptyTitle);
    }
    if title.chars().count() > MAX_TITLE_LEN {
        return Err(TaskError::TitleTooLong { max: MAX_TITLE_LEN });
    }
    Ok(title.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_the_title_and_rejects_an_empty_one() {
        let item = Task::new("  pan  ".to_owned(), false).unwrap();
        assert_eq!(item.title, "pan");
        assert_eq!(
            Task::new("   ".to_owned(), false).unwrap_err(),
            TaskError::EmptyTitle
        );
    }

    #[test]
    fn rejects_a_title_over_the_limit() {
        let long = "x".repeat(MAX_TITLE_LEN + 1);
        assert_eq!(
            Task::new(long, false).unwrap_err(),
            TaskError::TitleTooLong { max: MAX_TITLE_LEN }
        );
    }

    #[test]
    fn survives_a_round_trip_through_a_row() {
        let item = Task::new("pan".to_owned(), true).unwrap();
        let row = Row::zip(<Task as Persist>::COLUMNS, &item.to_values()).unwrap();
        assert_eq!(<Task as Persist>::from_row(&row).unwrap(), item);
    }
}
