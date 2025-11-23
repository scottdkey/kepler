// API module for path: /templates/helm/{command}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmShow(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/templates/helm/{command}");
    client.get(&url).send().await?.json().await
}

