use ethers::providers::{Http, Provider};
use std::{str::FromStr, sync::Arc};

pub async fn create_http_provider(url: &str) -> Arc<Provider<Http>> {
    let http = Http::from_str(url).unwrap();

    Arc::new(Provider::new(http))
}
