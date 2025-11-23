// API module for path: /accounts/{account_id}/builds/repos/connections

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn upsertRepoConnection(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/repos/connections");
    client.put(&url).send().await?.json().await
}

