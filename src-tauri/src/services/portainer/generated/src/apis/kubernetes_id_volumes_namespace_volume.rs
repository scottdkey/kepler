// API module for path: /kubernetes/{id}/volumes/{namespace}/{volume}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesVolume(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/volumes/{namespace}/{volume}");
    client.get(&url).send().await?.json().await
}

