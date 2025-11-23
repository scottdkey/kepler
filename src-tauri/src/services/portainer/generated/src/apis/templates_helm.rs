// API module for path: /templates/helm

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmRepoSearch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/templates/helm");
    client.get(&url).send().await?.json().await
}

