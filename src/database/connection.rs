use sqlx::sqlite::{SqlitePool, SqliteConnectOptions};
use std::str::FromStr;
use tracing::info;

// Application state containing database pool
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

// Database initialization
pub async fn init_database(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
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
