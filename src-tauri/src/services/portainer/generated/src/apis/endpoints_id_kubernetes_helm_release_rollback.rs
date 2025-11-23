// API module for path: /endpoints/{id}/kubernetes/helm/{release}/rollback

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmRollback(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/kubernetes/helm/{release}/rollback");
    client.post(&url).send().await?.json().await
}

