// API module for path: /open_amt/{id}/devices

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn OpenAMTDevices(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/open_amt/{id}/devices");
    client.get(&url).send().await?.json().await
}

