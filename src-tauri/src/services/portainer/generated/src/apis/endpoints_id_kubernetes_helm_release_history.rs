// API module for path: /endpoints/{id}/kubernetes/helm/{release}/history

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmGetHistory(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/kubernetes/helm/{release}/history");
    client.get(&url).send().await?.json().await
}

