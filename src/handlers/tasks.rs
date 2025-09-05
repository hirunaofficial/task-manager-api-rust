use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use chrono::Utc;
use tracing::{info, error};

use crate::database::{AppState, row_to_task};
use crate::models::{Task, CreateTaskRequest, UpdateTaskRequest};

// Get all tasks
pub async fn get_tasks(State(state): State<AppState>) -> Result<Json<Vec<Task>>, StatusCode> {
    let rows = sqlx::query("SELECT id, title, description, completed, created_at FROM tasks ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .map_err(|e| {
            error!("Failed to fetch tasks: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let tasks: Result<Vec<Task>, _> = rows.iter().map(row_to_task).collect();
    
    tasks
        .map(Json)
        .map_err(|e| {
            error!("Failed to convert rows to tasks: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

// Get task by ID
pub async fn get_task(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Task>, StatusCode> {
    let row = sqlx::query("SELECT id, title, description, completed, created_at FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| {
            error!("Failed to fetch task {}: {}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    match row {
        Some(row) => {
            let task = row_to_task(&row).map_err(|e| {
                error!("Failed to convert row to task: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            Ok(Json(task))
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

// Create new task
pub async fn create_task(
    State(state): State<AppState>,
    Json(request): Json<CreateTaskRequest>,
) -> Result<Json<Task>, StatusCode> {
    let now = Utc::now();
    let created_at_str = now.to_rfc3339();

    let result = sqlx::query(
        "INSERT INTO tasks (title, description, completed, created_at) VALUES (?, ?, ?, ?)"
    )
    .bind(&request.title)
    .bind(&request.description)
    .bind(false)
    .bind(&created_at_str)
    .execute(&state.db)
    .await
    .map_err(|e| {
        error!("Failed to create task: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let task = Task {
        id: result.last_insert_rowid(),
        title: request.title,
        description: request.description,
        completed: false,
        created_at: now,
    };

    info!("Created task with ID: {}", task.id);
    Ok(Json(task))
}

// Update existing task
pub async fn update_task(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(request): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, StatusCode> {
    // First, check if task exists
    let existing_row = sqlx::query("SELECT id, title, description, completed, created_at FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| {
            error!("Failed to fetch task {}: {}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let existing_task = match existing_row {
        Some(row) => row_to_task(&row).map_err(|e| {
            error!("Failed to convert row to task: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?,
        None => return Err(StatusCode::NOT_FOUND),
    };

    // Update with new values or keep existing ones
    let new_title = request.title.unwrap_or(existing_task.title);
    let new_description = request.description.or(existing_task.description);
    let new_completed = request.completed.unwrap_or(existing_task.completed);

    sqlx::query("UPDATE tasks SET title = ?, description = ?, completed = ? WHERE id = ?")
        .bind(&new_title)
        .bind(&new_description)
        .bind(new_completed)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| {
            error!("Failed to update task {}: {}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let updated_task = Task {
        id,
        title: new_title,
        description: new_description,
        completed: new_completed,
        created_at: existing_task.created_at,
    };

    info!("Updated task with ID: {}", id);
    Ok(Json(updated_task))
}

// Delete task
pub async fn delete_task(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| {
            error!("Failed to delete task {}: {}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if result.rows_affected() == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        info!("Deleted task with ID: {}", id);
        Ok(StatusCode::NO_CONTENT)
    }
}
