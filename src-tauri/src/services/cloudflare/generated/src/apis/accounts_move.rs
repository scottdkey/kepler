// API module for path: /accounts/move

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Accounts_batchMoveAccounts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/move");
    client.post(&url).send().await?.json().await
}

