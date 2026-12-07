use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::models::{CreateItemRequest, Item, UpdateItemRequest};

/// Application error type mapped to JSON HTTP responses.
pub enum AppError {
    NotFound(String),
    BadRequest(String),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal database error".to_string(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

/// Health check endpoint that verifies database connectivity.
pub async fn health_check(State(pool): State<PgPool>) -> Result<Json<Value>, AppError> {
    sqlx::query("SELECT 1").execute(&pool).await?;
    Ok(Json(json!({
        "status": "ok",
        "database": "connected"
    })))
}

/// Lists all items ordered by ID ascending.
pub async fn list_items(State(pool): State<PgPool>) -> Result<Json<Vec<Item>>, AppError> {
    let items = sqlx::query_as::<_, Item>(
        "SELECT id, name, description, quantity, created_at, updated_at
         FROM items
         ORDER BY id ASC",
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(items))
}

/// Fetches a single item by ID.
pub async fn get_item(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Item>, AppError> {
    let item = sqlx::query_as::<_, Item>(
        "SELECT id, name, description, quantity, created_at, updated_at
         FROM items
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Item with id {} not found", id)))?;

    Ok(Json(item))
}

/// Creates a new item.
pub async fn create_item(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateItemRequest>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("Field 'name' cannot be empty".to_string()));
    }

    let quantity = payload.quantity.unwrap_or(0);
    if quantity < 0 {
        return Err(AppError::BadRequest("Field 'quantity' cannot be negative".to_string()));
    }

    let item = sqlx::query_as::<_, Item>(
        "INSERT INTO items (name, description, quantity)
         VALUES ($1, $2, $3)
         RETURNING id, name, description, quantity, created_at, updated_at",
    )
    .bind(name)
    .bind(payload.description)
    .bind(quantity)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

/// Updates an existing item by ID.
pub async fn update_item(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateItemRequest>,
) -> Result<Json<Item>, AppError> {
    let existing = sqlx::query_as::<_, Item>(
        "SELECT id, name, description, quantity, created_at, updated_at
         FROM items
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Item with id {} not found", id)))?;

    let new_name = match payload.name {
        Some(n) => {
            let trimmed = n.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::BadRequest("Field 'name' cannot be empty".to_string()));
            }
            trimmed
        }
        None => existing.name,
    };

    let new_description = payload.description.or(existing.description);
    let new_quantity = payload.quantity.unwrap_or(existing.quantity);
    if new_quantity < 0 {
        return Err(AppError::BadRequest("Field 'quantity' cannot be negative".to_string()));
    }

    let updated = sqlx::query_as::<_, Item>(
        "UPDATE items
         SET name = $1, description = $2, quantity = $3, updated_at = NOW()
         WHERE id = $4
         RETURNING id, name, description, quantity, created_at, updated_at",
    )
    .bind(new_name)
    .bind(new_description)
    .bind(new_quantity)
    .bind(id)
    .fetch_one(&pool)
    .await?;

    Ok(Json(updated))
}

/// Deletes an item by ID.
pub async fn delete_item(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, AppError> {
    let result = sqlx::query("DELETE FROM items WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Item with id {} not found", id)));
    }

    Ok(Json(json!({
        "message": format!("Item with id {} deleted", id)
    })))
}
