use sqlx::PgPool;

pub async fn insert_transfer(
    pool: &PgPool,
    from: String,
    to: String,
    value: String,
    tx_hash: String,
    block_number: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO transfers (from_addr, to_addr, value, tx_hash, block_number)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT DO NOTHING
        "#,
    )
    .bind(from)
    .bind(to)
    .bind(value)
    .bind(tx_hash)
    .bind(block_number)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_last_block(pool: &PgPool) -> Result<i64, sqlx::Error> {
    let last_block = sqlx::query_scalar::<_, Option<i64>>(
        r#"
        SELECT MAX(block_number)
        FROM transfers
        "#,
    )
    .fetch_one(pool)
    .await?;

    Ok(last_block.unwrap_or(0))
}

pub async fn update_last_block(
    pool: &PgPool,
    block: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE indexer_state SET last_block = $1 WHERE id = 1",
    )
    .bind(block)
    .execute(pool)
    .await?;

    Ok(())
}
