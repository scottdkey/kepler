// API module for path: /edge_stacks/create/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeStackCreateFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_stacks/create/file");
    client.post(&url).send().await?.json().await
}

