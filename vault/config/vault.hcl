
ui = true

listener "tcp" {
  address       = "0.0.0.0:8200"
  tls_disable   = false
  tls_cert_file = "/vault/tls/vault.pem"
  tls_key_file  = "/vault/tls/vault-key.pem"
}

storage "file" {
  path = "/vault/data"
}

api_addr = "https://vault:8200"
