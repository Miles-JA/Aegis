use crate::models::vault::{
    GeneratedDataKey, VaultDataKeyResponse, VaultDecryptResponse,
};

use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Client;
use zeroize::Zeroizing;

pub struct VaultClient {
    address: String,
    token: String,
    client: Client,
}

impl VaultClient {
    pub fn new() -> Result<Self> {
        let address = std::env::var("VAULT_ADDR")
            .context("VAULT_ADDR is not set")?;

        let token = std::env::var("VAULT_TOKEN")
            .context("VAULT_TOKEN is not set")?;

        Ok(Self {
            address: address.trim_end_matches('/').to_string(),
            token,
            client: Client::new(),
        })
    }

    pub async fn generate_data_key(&self) -> Result<GeneratedDataKey> {
        let url = format!(
            "{}/v1/transit/datakey/plaintext/aegis-key",
            self.address
        );

        let response = self.client
            .post(&url)
            .header("X-Vault-Token", &self.token)
            .send()
            .await?
            .error_for_status()
            .context("Vault failed to generate datakey")?;

        let vault_response: VaultDataKeyResponse =
            response.json().await?;

        let plaintext = STANDARD
            .decode(vault_response.data.plaintext.as_bytes())
            .context("Failed to decode plaintext data key")?;

         if plaintext.len() != 32 {
            anyhow::bail!("Vault returned an unexpected data key length");
        }

        Ok(GeneratedDataKey {
            plaintext: zeroize::Zeroizing::new(plaintext),
            wrapped_key: vault_response.data.ciphertext,
        })
    }

    pub async fn decrypt_data_key(
        &self,
        wrapped_key: &str,
    ) -> Result<Zeroizing<Vec<u8>>> {

        let url = format!(
            "{}/v1/transit/decrypt/aegis-key",
            self.address
        );

        let response = self.client
            .post(&url)
            .header("X-Vault-Token", &self.token)
            .json(&serde_json::json!({
                "ciphertext": wrapped_key
            }))
            .send()
            .await?
            .error_for_status()
            .context("Vault failed to decrypt the data key")?;

        let vault_response: VaultDecryptResponse =
            response.json().await?;

        let plaintext = Zeroizing::new(
            STANDARD
                .decode(vault_response.data.plaintext.as_bytes())
                .context("Failed to decode Vault plaintext data key")?
        );

        if plaintext.len() != 32 {
            anyhow::bail!("Vault returned an unexpected data key length");
        }

        Ok(plaintext)
    }
}