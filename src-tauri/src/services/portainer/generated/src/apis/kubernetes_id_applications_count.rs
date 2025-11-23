// API module for path: /kubernetes/{id}/applications/count

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesApplicationsCount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/applications/count");
    client.get(&url).send().await?.json().await
}

