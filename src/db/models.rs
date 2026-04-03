use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Transfer {
    pub from_addr: String,
    pub to_value: String,
    pub value: String,
    pub tx_hash: Option<String>,
    pub block_number: Option<i64>,
}
