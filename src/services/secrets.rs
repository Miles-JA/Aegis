
use axum::Json;
use sqlx::PgPool;

use crate::{
    crypto::encryption::{self, decrypt_secret},
    services::vault_client::VaultClient,
    database::secrets::{
        insert_secret,
        insert_replication_record,
        select_secret,
    },
    models::secret::{
        CreateSecretRequest,
        CreateSecretResponse,
        GetSecretResponse,
        Secret,
    },
};

pub async fn create_secret(
    pool: &PgPool,
    vault: &VaultClient,
    Json(payload): Json<CreateSecretRequest>,
) -> Result<CreateSecretResponse, anyhow::Error> {
    let secret_id = uuid::Uuid::new_v4();

    // Encrypt the secret using Vault-generated DEK.
    let encrypted_data = encryption::encrypt_secret(
        &payload.value,
        vault,
    )
    .await?;

    let secret = Secret {
        id: secret_id,
        name: payload.name.clone(),
        ciphertext: encrypted_data.ciphertext,
        nonce: encrypted_data.nonce,
        encrypted_dek: encrypted_data.encrypted_dek,
        dek_nonce: encrypted_data.dek_nonce,
    };

    // Convert the encrypted record into JSON.
    let json_payload = serde_json::to_value(&secret)?;

    // Insert the secret and replication record atomically.
    let mut transaction = pool.begin().await?;

    insert_secret(&mut *transaction, &secret).await?;

    insert_replication_record(
        &mut *transaction,
        secret_id,
        &json_payload,
    )
    .await?;

    transaction.commit().await?;

    Ok(CreateSecretResponse {
        id: secret_id,
        name: payload.name,
    })
}

pub async fn retrieve_secret(
    pool: &PgPool,
    vault: &VaultClient,
    name: String,
) -> Result<GetSecretResponse, anyhow::Error> {
    let secret = select_secret(pool, &name).await?;

    // Vault unwraps the DEK before AES decrypts the secret.
    let decrypted_secret = decrypt_secret(&secret, vault).await?;

    Ok(GetSecretResponse {
        name,
        secret: decrypted_secret,
    })
}