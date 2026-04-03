use crate::db::models::Transfer;
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;
use sqlx::{FromRow, PgPool};

#[derive(Deserialize)]
pub struct TransferQuery {
    pub address: Option<String>,
    pub limit: Option<i64>,
}

#[derive(FromRow)]
struct ApiKeyRecord {
    requests_used: i64,
    request_limit: i64,
}

pub async fn get_transfers(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Query(params): Query<TransferQuery>,
) -> Result<Response, StatusCode> {
    let api_key = headers
        .get("x-api-key")
        .and_then(|key| key.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let key_record = sqlx::query_as::<_, ApiKeyRecord>(
        r#"
        SELECT requests_used, request_limit
        FROM api_keys
        WHERE api_key = $1
        "#,
    )
    .bind(api_key)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let key = match key_record {
        Some(k) => k,
        None => return Err(StatusCode::UNAUTHORIZED),
    };

    if key.requests_used >= key.request_limit {
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error": "Rate limit exceeded"
            })),
        )
            .into_response());
    }

    sqlx::query(
        r#"
        UPDATE api_keys
        SET requests_used = requests_used + 1
        WHERE api_key = $1
        "#,
    )
    .bind(api_key)
    .execute(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let limit = params.limit.unwrap_or(10).max(1);

    let rows = if let Some(addr) = params.address {
        sqlx::query_as::<_, Transfer>(
            r#"
            SELECT from_addr, to_addr, value, tx_hash, block_number
            FROM transfers
            WHERE from_addr = $1 OR to_addr = $1
            ORDER BY id DESC
            LIMIT $2
            "#,
        )
        .bind(addr)
        .bind(limit)
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    } else {
        sqlx::query_as::<_, Transfer>(
            r#"
            SELECT from_addr, to_addr, value, tx_hash, block_number
            FROM transfers
            ORDER BY id DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    };

    Ok(Json(rows).into_response())
}
