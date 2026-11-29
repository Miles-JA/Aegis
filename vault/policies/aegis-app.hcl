# Allow Aegis to generate data encryption keys
path "transit/datakey/plaintext/aegis-key" {
  capabilities = ["update"]
}

# Allow Aegis to decrypt previously wrapped data keys
path "transit/decrypt/aegis-key" {
  capabilities = ["update"]
}