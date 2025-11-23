// API module for path: /endpoints/{id}/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointSettingsUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/settings");
    client.put(&url).send().await?.json().await
}

