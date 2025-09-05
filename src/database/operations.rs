use chrono::{DateTime, Utc};
use sqlx::{Row, sqlite::SqliteRow};
use crate::models::Task;

// Convert SQLite row to Task struct
pub fn row_to_task(row: &SqliteRow) -> Result<Task, sqlx::Error> {
    let created_at_str: String = row.try_get("created_at")?;
    let created_at = DateTime::parse_from_rfc3339(&created_at_str)
        .map_err(|_| sqlx::Error::ColumnDecode {
            index: "created_at".to_string(),
            source: "Failed to parse datetime".into(),
        })?
        .with_timezone(&Utc);

    Ok(Task {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        description: row.try_get("description")?,
        completed: row.try_get::<bool, _>("completed")?,
        created_at,
    })
}
