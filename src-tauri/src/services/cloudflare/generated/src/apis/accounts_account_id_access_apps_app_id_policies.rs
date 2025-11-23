// API module for path: /accounts/{account_id}/access/apps/{app_id}/policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_policies_list_access_app_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}/policies");
    client.get(&url).send().await?.json().await
}

pub async fn access_policies_create_an_access_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}/policies");
    client.post(&url).send().await?.json().await
}

