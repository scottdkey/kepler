// API module for path: /endpoints/{id}/kubernetes/helm/{release}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/kubernetes/helm/{release}");
    client.delete(&url).send().await?.json().await
}

