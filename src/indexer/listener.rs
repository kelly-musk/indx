use crate::contract::erc20::{TransferFilter, USDC};
use crate::indexer::handler::transfer_event_handler;

use ethers::providers::{Http, Provider};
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

    let contract = USDC::new(contract_address, provider);
    println!("🚀 Listening for events...\n");

    let transfer_events = contract.event::<TransferFilter>();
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
                .await;
            }
            Err(e) => {
                println!("Error: {:?}", e);
            }
        }
    }
    Ok(())
}
