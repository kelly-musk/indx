mod api;
mod config;
mod contract;
mod db;
mod indexer;
mod provider;

use config::Config;
use db::connection::connect_db;
use ethers::types::Address;
use provider::create_http_provider;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let config = Config::load();

    let provider = create_http_provider(&config.http_url).await;

    let contract_address: Address = config.contract_addres.parse()?;

    let pool = connect_db(&config.database_url).await;
    let app = api::routes::create_router().with_state(pool.clone());
    let listener = TcpListener::bind("0.0.0.0:3000").await?;

    println!("🌐 API running on http://localhost:3000");

    let indexer_pool = pool.clone();
    let indexer_provider = provider.clone();

    tokio::spawn(async move {
        if let Err(error) =
            indexer::listener::start_listener(indexer_provider, contract_address, indexer_pool)
                .await
        {
            eprintln!("listener stopped: {error:?}");
        }
    });

    axum::serve(listener, app).await?;

    Ok(())
}
