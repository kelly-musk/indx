use axum::{
    http::StatusCode,
    extract::{Query, State},
    Json,
};
use serde::Deserialize;
use sqlx::PgPool;
use crate::db::models::Transfer;

#[derive(Deserialize)]
pub struct TransferQuery {
    pub address: Option<String>,
    pub limit: Option<i64>,
}

pub async fn get_transfers(
    State(pool): State<PgPool>,
    Query(params): Query<TransferQuery>,
) -> Result<Json<Vec<Transfer>>, StatusCode> {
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

    Ok(Json(rows))
}
