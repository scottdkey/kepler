// API module for path: /websocket/kubernetes-shell

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_websocket_kubernetes_shell(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/websocket/kubernetes-shell");
    client.get(&url).send().await?.json().await
}

