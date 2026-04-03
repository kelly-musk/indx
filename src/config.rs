pub struct Config {
    pub http_url: String,
    pub contract_addres: String,
    pub database_url: String,
}

impl Config {
    pub fn load() -> Self {
        Self {
            http_url: std::env::var("QUICK_NODE_URL").expect("WS_URL missing"),
            contract_addres: std::env::var("CONTRACT_ADDRESS").expect("CONTRACT_ADDRESS missing"),
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL missing"),
        }
    }
}
