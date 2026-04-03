use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Transfer {
    pub from_addr: String,
    pub to_addr: String,
    pub value: String,
    pub tx_hash: String,
    pub block_number: i64,
}
