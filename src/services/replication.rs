
use reqwest::{Certificate, Client};
use sqlx::PgPool;
use std::{fs, time::Duration};

use crate::database::secrets::{
    acknowledge_replication,
    get_pending_replication,
};

pub async fn run_replication_worker(
    pool: PgPool,
    targets: Vec<(String, String)>,
    token: String,
) {
    let ca_path = std::env::var("TLS_CA_PATH")
        .expect("TLS_CA_PATH must be set");

    let ca_pem = fs::read(ca_path)
        .expect("Failed to read TLS CA certificate");

    let certificate = Certificate::from_pem(&ca_pem)
        .expect("Failed to load TLS CA certificate");

    let client = Client::builder()
        .add_root_certificate(certificate)
        .build()
        .expect("Failed to create replication HTTPS client");

    println!("Replication worker started");

    loop {
        for (target_node, target_url) in &targets {
            let pending = match get_pending_replication(&pool, target_node).await {
                Ok(records) => records,
                Err(error) => {
                    eprintln!(
                        "Failed to fetch pending records for {target_node}: {error}"
                    );
                    continue;
                }
            };

            for (secret_id, payload) in pending {
                let url = format!(
                    "{}/internal/replicate",
                    target_url.trim_end_matches('/')
                );

                let result = client
                    .post(&url)
                    .header("x-replication-token", &token)
                    .json(&payload)
                    .send()
                    .await;

                match result {
                    Ok(response) if response.status().is_success() => {
                        match acknowledge_replication(
                            &pool,
                            secret_id,
                            target_node,
                        )
                        .await
                        {
                            Ok(()) => {
                                println!(
                                    "Secret {secret_id} replicated to {target_node}"
                                );
                            }
                            Err(error) => {
                                eprintln!(
                                    "Failed to acknowledge {secret_id} for {target_node}: {error}"
                                );
                            }
                        }
                    }

                    Ok(response) => {
                        eprintln!(
                            "Replication to {target_node} failed: HTTP {}",
                            response.status()
                        );
                    }

                    Err(error) => {
                        eprintln!(
                            "Could not connect to {target_node}: {error}"
                        );
                    }
                }
            }
        }

        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}
