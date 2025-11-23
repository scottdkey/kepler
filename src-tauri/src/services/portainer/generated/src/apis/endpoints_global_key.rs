// API module for path: /endpoints/global-key

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointCreateGlobalKey(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/global-key");
    client.post(&url).send().await?.json().await
}

