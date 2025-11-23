// API module for path: /websocket/pod

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_websocket_pod(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/websocket/pod");
    client.get(&url).send().await?.json().await
}

