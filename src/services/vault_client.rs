
use crate::models::vault::{
    GeneratedDataKey, VaultDataKeyResponse, VaultDecryptResponse,
};

use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{Certificate, Client};
use std::fs;
use zeroize::Zeroizing;

#[derive(Clone)]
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

        let ca_path = std::env::var("TLS_CA_PATH")
            .context("TLS_CA_PATH is not set")?;

        let ca_pem = fs::read(ca_path)
            .context("Failed to read TLS CA certificate")?;

        let certificate = Certificate::from_pem(&ca_pem)
            .context("Failed to load TLS CA certificate")?;

        let client = Client::builder()
            .add_root_certificate(certificate)
            .build()
            .context("Failed to create HTTPS client")?;

        Ok(Self {
            address: address.trim_end_matches('/').to_string(),
            token,
            client,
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
            .await
            .context("Could not connect to Vault")?;

        let status = response.status();

        let body = response.text()
            .await
            .context("Could not read Vault response")?;

        if !status.is_success() {
            anyhow::bail!(
                "Vault returned HTTP {}: {}",
                status,
                body
            );
        }

        let vault_response: VaultDataKeyResponse =
            serde_json::from_str(&body)
                .context("Invalid Vault datakey response")?;

        let plaintext = STANDARD
            .decode(vault_response.data.plaintext.as_bytes())
            .context("Failed to decode plaintext data key")?;

        if plaintext.len() != 32 {
            anyhow::bail!("Vault returned an unexpected data key length");
        }

        Ok(GeneratedDataKey {
            plaintext: Zeroizing::new(plaintext),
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
            .await
            .context("Could not connect to Vault")?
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
