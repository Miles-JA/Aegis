
use sqlx::{PgConnection, PgPool};
use crate::models::secret::Secret;
use serde_json::Value;
use uuid::Uuid;

pub async fn insert_secret(
    connection: &mut PgConnection,
    payload: &Secret,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO secrets (id, name, ciphertext, nonce, encrypted_dek, dek_nonce)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(payload.id)
    .bind(&payload.name)
    .bind(&payload.ciphertext)
    .bind(&payload.nonce)
    .bind(&payload.encrypted_dek)
    .bind(&payload.dek_nonce)
    .execute(&mut *connection)
    .await?;

    Ok(())
}

pub async fn insert_replication_record(
    connection: &mut PgConnection,
    secret_id: Uuid,
    payload: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO replication_queue (secret_id, payload)
        VALUES ($1, $2)
        "#,
    )
    .bind(secret_id)
    .bind(payload)
    .execute(&mut *connection)
    .await?;

    Ok(())
}

pub async fn insert_replicated_secret(
    pool: &PgPool,
    payload: &Secret,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO secrets (id, name, ciphertext, nonce, encrypted_dek, dek_nonce)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (id) DO NOTHING
        "#,
    )
    .bind(payload.id)
    .bind(&payload.name)
    .bind(&payload.ciphertext)
    .bind(&payload.nonce)
    .bind(&payload.encrypted_dek)
    .bind(&payload.dek_nonce)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn select_secret(
    pool: &PgPool,
    name: &String,
) -> Result<Secret, sqlx::Error> {
    let secret = sqlx::query_as::<_, Secret>(
        "SELECT * FROM secrets WHERE name = $1"
    )
    .bind(name)
    .fetch_one(pool)
    .await?;

    Ok(secret)
}

// Get records that haven't been acknowledged by a target node.
pub async fn get_pending_replication(
    pool: &PgPool,
    target_node: &str,
) -> Result<Vec<(Uuid, Value)>, sqlx::Error> {
    let records = sqlx::query_as::<_, (Uuid, Value)>(
        r#"
        SELECT rq.secret_id, rq.payload
        FROM replication_queue rq
        WHERE NOT EXISTS (
            SELECT 1
            FROM replication_acknowledgements ra
            WHERE ra.secret_id = rq.secret_id
              AND ra.target_node = $1
              AND ra.acknowledged_at IS NOT NULL
        )
        ORDER BY rq.created_at ASC
        "#,
    )
    .bind(target_node)
    .fetch_all(pool)
    .await?;

    Ok(records)
}

// Mark a record as successfully delivered to a target node.
pub async fn acknowledge_replication(
    pool: &PgPool,
    secret_id: Uuid,
    target_node: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO replication_acknowledgements
            (secret_id, target_node, acknowledged_at)
        VALUES ($1, $2, NOW())
        ON CONFLICT (secret_id, target_node)
        DO UPDATE SET acknowledged_at = NOW()
        "#,
    )
    .bind(secret_id)
    .bind(target_node)
    .execute(pool)
    .await?;

    Ok(())
}
