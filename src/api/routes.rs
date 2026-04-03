use crate::api::handlers::get_transfers;
use axum::{Router, routing::get};
use sqlx::PgPool;

pub fn create_router() -> Router<PgPool> {
    Router::new().route("/transfers", get(get_transfers))
}
