#![allow(unused_imports)]

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::{SqlitePool, SqliteConnectOptions}, Row};
use std::{env, str::FromStr};
use tower_http::cors::CorsLayer;
use tracing::{info, error};

// Task model with all required fields
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
}

// Request structures for creating and updating tasks
#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
}

// Health check response
#[derive(Serialize)]
struct HealthResponse {
    status: String,
    timestamp: DateTime<Utc>,
}

// Application state containing database pool
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

// Database initialization
async fn init_database(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    info!("Connecting to database: {}", database_url);
    
    // Use SqliteConnectOptions to enable create_if_missing
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true);
    
    let pool = SqlitePool::connect_with(options).await?;
    
    // Create tasks table if it doesn't exist
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            completed BOOLEAN NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(&pool)
    .await?;
    
    info!("Database initialized successfully");
    Ok(pool)
}

// Convert SQLite row to Task struct
fn row_to_task(row: &sqlx::sqlite::SqliteRow) -> Result<Task, sqlx::Error> {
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

// Health check endpoint
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        timestamp: Utc::now(),
    })
}

// Get all tasks
async fn get_tasks(State(state): State<AppState>) -> Result<Json<Vec<Task>>, StatusCode> {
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
async fn get_task(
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
async fn create_task(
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
async fn update_task(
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
async fn delete_task(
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Get configuration from environment variables or use defaults
    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://tasks.db".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    // Initialize database
    let db_pool = init_database(&database_url).await?;

    // Create application state
    let app_state = AppState { db: db_pool };

    // Build the router with all endpoints
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/tasks", get(get_tasks).post(create_task))
        .route("/tasks/:id", get(get_task).put(update_task).delete(delete_task))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    // Start the server
    let addr = format!("0.0.0.0:{}", port);
    info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    println!("🚀 Task Manager API Server running on http://localhost:{}", port);
    println!("📋 API Endpoints:");
    println!("   GET    /health        - Health check");
    println!("   GET    /tasks         - Get all tasks");
    println!("   GET    /tasks/:id     - Get task by ID");
    println!("   POST   /tasks         - Create new task");
    println!("   PUT    /tasks/:id     - Update task");
    println!("   DELETE /tasks/:id     - Delete task");
    println!();
    println!("📖 Example usage:");
    println!("   curl http://localhost:{}/health", port);
    println!("   curl -X POST http://localhost:{}/tasks \\", port);
    println!("     -H \"Content-Type: application/json\" \\");
    println!("     -d '{{\"title\": \"Sample Task\", \"description\": \"A sample task\"}}'");

    axum::serve(listener, app).await?;

    Ok(())
}
