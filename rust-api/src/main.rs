use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Document {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
pub struct CreateDocument {
    pub title: String,
    pub content: String,
}

#[derive(Deserialize)]
pub struct UpdateDocument {
    pub title: Option<String>,
    pub content: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

async fn health() -> &'static str {
    "ok"
}

async fn get_documents(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Document>>, StatusCode> {
    let docs = sqlx::query_as::<_, Document>(
        "SELECT id, title, content, created_at, updated_at FROM documents ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(docs))
}

async fn get_document(Path(id): Path<Uuid>, State(state): State<Arc<AppState>>) -> Result<Json<Document>, StatusCode> {
    let doc = sqlx::query_as::<_, Document>(
        "SELECT id, title, content, created_at, updated_at FROM documents WHERE id = $1"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(doc))
}

async fn create_document(State(state): State<Arc<AppState>>, Json(payload): Json<CreateDocument>) -> Result<(StatusCode, Json<Document>), StatusCode> {
    let doc = sqlx::query_as::<_, Document>(
        "INSERT INTO documents (id, title, content, created_at, updated_at) VALUES ($1, $2, $3, NOW(), NOW()) RETURNING id, title, content, created_at, updated_at"
    )
    .bind(Uuid::new_v4())
    .bind(payload.title)
    .bind(payload.content)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((StatusCode::CREATED, Json(doc)))
}

async fn update_document(Path(id): Path<Uuid>, State(state): State<Arc<AppState>>, Json(payload): Json<UpdateDocument>) -> Result<Json<Document>, StatusCode> {
    let doc = sqlx::query_as::<_, Document>(
        "UPDATE documents SET title = COALESCE($2, title), content = COALESCE($3, content), updated_at = NOW() WHERE id = $1 RETURNING id, title, content, created_at, updated_at"
    )
    .bind(id)
    .bind(payload.title)
    .bind(payload.content)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(doc))
}

async fn delete_document(Path(id): Path<Uuid>, State(state): State<Arc<AppState>>) -> StatusCode {
    let result = sqlx::query("DELETE FROM documents WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await;
    match result {
        Ok(r) if r.rows_affected() > 0 => StatusCode::NO_CONTENT,
        _ => StatusCode::NOT_FOUND,
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL должен быть задан");
    let pool = PgPool::connect(&database_url).await.expect("Не удалось подключиться к БД");
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS documents (id UUID PRIMARY KEY, title TEXT NOT NULL, content TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL, updated_at TIMESTAMPTZ NOT NULL)"
    )
    .execute(&pool)
    .await
    .expect("Не удалось создать таблицу");
    let state = Arc::new(AppState { db: pool });
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/documents", get(get_documents).post(create_document))
        .route("/api/documents/:id", get(get_document).put(update_document).delete(delete_document))
        .layer(CorsLayer::permissive())
        .with_state(state);
    let port = std::env::var("PORT").unwrap_or("8080".to_string());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await.unwrap();
    tracing::info!("Сервер запущен на порту {}", port);
    axum::serve(listener, app).await.unwrap();
}
