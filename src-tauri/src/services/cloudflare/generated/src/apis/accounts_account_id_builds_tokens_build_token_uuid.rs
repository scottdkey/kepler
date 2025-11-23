// API module for path: /accounts/{account_id}/builds/tokens/{build_token_uuid}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn deleteBuildToken(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/tokens/{build_token_uuid}");
    client.delete(&url).send().await?.json().await
}

