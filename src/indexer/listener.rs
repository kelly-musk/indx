use crate::contract::erc20::{TransferFilter, USDC};
use crate::db::queries::{get_last_block, update_last_block};
use crate::indexer::handler::transfer_event_handler;

use ethers::providers::{Http, Middleware, Provider};
use ethers::types::Address;
use futures_util::StreamExt;
use sqlx::PgPool;
use std::sync::Arc;

pub async fn start_listener(
    provider: Arc<Provider<Http>>,
    contract_address: Address,
    pool: PgPool,
) -> anyhow::Result<()> {
    println!("Connection in progress 🚀\n");

    let contract = USDC::new(contract_address, provider.clone());
    println!("🚀 Listening for events...\n");

    let latest_block = provider.get_block_number().await?.as_u64();

    let last_block = get_last_block(&pool).await?;
    println!("Backfilling from {} to {}", last_block, latest_block);

    let mut current_block = last_block.max(0) as u64;
    const CHUNK_SIZE: u64 = 2000;

    while current_block <= latest_block {
        let to_block = (current_block + CHUNK_SIZE).min(latest_block);
        println!("Backfilling chunk from {} to {}", current_block, to_block);

        let past_events = contract
            .event::<TransferFilter>()
            .from_block(current_block)
            .to_block(to_block)
            .query_with_meta()
            .await?;

        for (event, meta) in past_events {
            transfer_event_handler(
                &pool,
                event,
                Some(meta.transaction_hash),
                Some(meta.block_number.as_u64()),
            )
            .await?;
            update_last_block(&pool, meta.block_number.as_u64() as i64).await?;
        }

        update_last_block(&pool, to_block as i64).await?;
        current_block = to_block + 1;
    }

    let transfer_events = contract
        .event::<TransferFilter>()
        .from_block(latest_block + 1);

    let mut stream = transfer_events.stream_with_meta().await?;

    while let Some(event) = stream.next().await {
        match event {
            Ok((log, meta)) => {
                transfer_event_handler(
                    &pool,
                    log,
                    Some(meta.transaction_hash),
                    Some(meta.block_number.as_u64()),
                )
                .await?;
                update_last_block(&pool, meta.block_number.as_u64() as i64).await?;
            }
            Err(e) => {
                println!("Error: {:?}", e);
            }
        }
    }
    Ok(())
}
