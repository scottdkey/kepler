// API module for path: /kubernetes/{id}/volumes/count

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAllKubernetesVolumesCount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/volumes/count");
    client.get(&url).send().await?.json().await
}

