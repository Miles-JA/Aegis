use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Client;
use serde::Deserialize;
use anyhow::{Context, Result};
use zeroize::Zeroizing;

#[derive(Deserialize)]
pub struct VaultDataKeyResponse {
    pub(crate) data: VaultDataKey,
}

#[derive(Deserialize)]
pub struct VaultDataKey {
    #[serde(deserialize_with = "deserialize_zeroizing")]
    pub(crate) plaintext: Zeroizing<String>,
    pub(crate) ciphertext: String,
}

fn deserialize_zeroizing<'de, D>(
    deserializer: D,
) -> Result<Zeroizing<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    String::deserialize(deserializer).map(Zeroizing::new)
}

pub struct GeneratedDataKey {
    pub plaintext: zeroize::Zeroizing<Vec<u8>>,
    pub wrapped_key: String,
}

#[derive(Deserialize)]
pub struct VaultDecryptResponse {
    pub(crate) data: VaultDecryptData,
}

#[derive(Deserialize)]
pub struct VaultDecryptData {
    #[serde(deserialize_with = "deserialize_zeroizing")]
    pub(crate) plaintext: Zeroizing<String>,
}