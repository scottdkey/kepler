// API module for path: /endpoints/{id}/forceupdateservice

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn endpointForceUpdateService(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/forceupdateservice");
    client.put(&url).send().await?.json().await
}

