// API module for path: /accounts/{account_id}/rules/lists

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn lists_get_lists(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists");
    client.get(&url).send().await?.json().await
}

pub async fn lists_create_a_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists");
    client.post(&url).send().await?.json().await
}

