// API module for path: /websocket/attach

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_websocket_attach(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/websocket/attach");
    client.get(&url).send().await?.json().await
}

