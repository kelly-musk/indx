use crate::contract::erc20::TransferFilter;
use crate::db::queries::insert_transfer;
use ethers::types::H256;
use sqlx::PgPool;

pub async fn transfer_event_handler(
    pool: &PgPool,
    event: TransferFilter,
    tx_hash: Option<H256>,
    block_number: Option<u64>,
) {
    let tx_hash = match tx_hash {
        Some(hash) => hash.to_string(),
        None => {
            eprintln!("Missing tx hash for transfer event");
            return;
        }
    };

    let block_number = match block_number {
        Some(number) => number as i64,
        None => {
            eprintln!("Missing block number for transfer event");
            return;
        }
    };

    println!(
        "transfer from: {:?} to: {:?}, value: {:?}, tx_hash: {}, block_number: {}",
        event.from, event.to, event.value, tx_hash, block_number
    );

    let _ = insert_transfer(
        pool,
        event.from.to_string(),
        event.to.to_string(),
        event.value.to_string(),
        tx_hash,
        block_number,
    )
    .await;
}
