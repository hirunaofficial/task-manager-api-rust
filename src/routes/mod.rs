#![allow(unused_imports)]

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use tower_http::cors::CorsLayer;

use crate::database::AppState;
use crate::handlers::{health_check, get_tasks, get_task, create_task, update_task, delete_task};

pub fn create_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_check))
        .route("/tasks", get(get_tasks).post(create_task))
        .route("/tasks/:id", get(get_task).put(update_task).delete(delete_task))
        .layer(CorsLayer::permissive())
}
