// API module for path: /accounts/{account_id}/builds/repos/connections/{repo_connection_uuid}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn deleteRepoConnection(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/repos/connections/{repo_connection_uuid}");
    client.delete(&url).send().await?.json().await
}

