CREATE TABLE transfers (
    id SERIAL PRIMARY KEY,
    from_addr TEXT NOT NULL,
    to_addr TEXT NOT NULL,
    value TEXT NOT NULL,
    tx_hash TEXT,
    block_number BIGINT,
    created_at TIMESTAMP DEFAULT NOW(),

    UNIQUE(tx_hash, block_number)
);
