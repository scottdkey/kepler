// API module for path: /accounts/{account_id}/access/policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_policies_list_access_reusable_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/policies");
    client.get(&url).send().await?.json().await
}

pub async fn access_policies_create_an_access_reusable_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/policies");
    client.post(&url).send().await?.json().await
}

