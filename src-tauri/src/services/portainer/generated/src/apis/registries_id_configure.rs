// API module for path: /registries/{id}/configure

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn RegistryConfigure(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/registries/{id}/configure");
    client.post(&url).send().await?.json().await
}

