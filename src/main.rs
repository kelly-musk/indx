mod config;
mod contract;
mod db;
mod indexer;
mod provider;

use config::Config;
use db::connection::connect_db;
use ethers::types::Address;
use provider::create_http_provider;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let config = Config::load();

    let provider = create_http_provider(&config.http_url).await;

    let contract_address: Address = config.contract_addres.parse()?;

    let pool = connect_db(&config.database_url).await;

    indexer::listener::start_listener(provider, contract_address, pool).await?;

    Ok(())
}
