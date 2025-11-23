// API module for path: /system/nodes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn systemNodesCount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/system/nodes");
    client.get(&url).send().await?.json().await
}

