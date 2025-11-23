// API module for path: /edge_stacks/{id}/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeStackFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_stacks/{id}/file");
    client.get(&url).send().await?.json().await
}

