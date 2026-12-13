
mod api;
mod models;
mod services;
mod crypto;
mod database;

use axum_server::tls_rustls::RustlsConfig;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let node_id = std::env::var("NODE_ID")
        .unwrap_or_else(|_| "unknown".to_string());

    let node_role = std::env::var("NODE_ROLE")
        .unwrap_or_else(|_| "unknown".to_string());

    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8001".to_string());

    let pool = database::create_pool()
        .await
        .expect("Failed to connect to PostgreSQL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    println!("Connected to PostgreSQL!");

    let vault = services::vault_client::VaultClient::new()
        .expect("Failed to initialise Vault");

    // Start replication worker on the primary node only.
    if node_role == "primary" {
        let replication_pool = pool.clone();

        let replication_token = std::env::var("REPLICATION_TOKEN")
            .expect("REPLICATION_TOKEN must be set on primary node");

        let node2_url = std::env::var("NODE2_URL")
            .expect("NODE2_URL must be set");

        let node3_url = std::env::var("NODE3_URL")
            .expect("NODE3_URL must be set");

        tokio::spawn(async move {
            services::replication::run_replication_worker(
                replication_pool,
                vec![
                    ("node2".to_string(), node2_url),
                    ("node3".to_string(), node3_url),
                ],
                replication_token,
            )
            .await;
        });

        println!("Replication worker started on primary node");
    }

    let app = api::routes::create_router(pool, vault);

    // Load this node's TLS certificate and private key.
    let cert_path = std::env::var("TLS_CERT_PATH")
        .expect("TLS_CERT_PATH must be set");

    let key_path = std::env::var("TLS_KEY_PATH")
        .expect("TLS_KEY_PATH must be set");

    let tls_config = RustlsConfig::from_pem_file(
        cert_path,
        key_path,
    )
    .await
    .expect("Failed to load TLS certificates");

    let address: SocketAddr = format!("0.0.0.0:{}", port)
        .parse()
        .expect("Invalid server address");

    println!(
        "Aegis {} running as {} with HTTPS on port {}",
        node_id, node_role, port
    );

    axum_server::bind_rustls(address, tls_config)
        .serve(app.into_make_service())
        .await
        .expect("HTTPS server failed");
}
