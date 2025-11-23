// API module for path: /kubernetes/{id}/applications

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesApplications(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/applications");
    client.get(&url).send().await?.json().await
}

