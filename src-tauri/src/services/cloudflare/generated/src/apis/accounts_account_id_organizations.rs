// API module for path: /accounts/{account_id}/organizations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Accounts_listAccountOrganizations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/organizations");
    client.get(&url).send().await?.json().await
}

