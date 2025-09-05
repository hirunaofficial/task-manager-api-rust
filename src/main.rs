mod database;
mod handlers;
mod models;
mod routes;

use std::env;
use tracing::info;

use database::{init_database, AppState};
use routes::create_routes;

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
    let app = create_routes().with_state(app_state);

    // Start the server
    let addr = format!("0.0.0.0:{}", port);
    info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    println!("Task Manager API Server running on http://localhost:{}", port);
    println!("API Endpoints:");
    println!("   GET    /health        - Health check");
    println!("   GET    /tasks         - Get all tasks");
    println!("   GET    /tasks/:id     - Get task by ID");
    println!("   POST   /tasks         - Create new task");
    println!("   PUT    /tasks/:id     - Update task");
    println!("   DELETE /tasks/:id     - Delete task");
    println!();
    println!("Example usage:");
    println!("   curl http://localhost:{}/health", port);
    println!("   curl -X POST http://localhost:{}/tasks \\", port);
    println!("     -H \"Content-Type: application/json\" \\");
    println!("     -d '{{\"title\": \"Sample Task\", \"description\": \"A sample task\"}}'");

    axum::serve(listener, app).await?;

    Ok(())
}
