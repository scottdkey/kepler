// API module for path: /accounts/{account_id}/roles

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_roles_list_roles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/roles");
    client.get(&url).send().await?.json().await
}

