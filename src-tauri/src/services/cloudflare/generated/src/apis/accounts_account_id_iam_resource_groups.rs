// API module for path: /accounts/{account_id}/iam/resource_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_resource_group_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/resource_groups");
    client.get(&url).send().await?.json().await
}

pub async fn account_resource_group_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/resource_groups");
    client.post(&url).send().await?.json().await
}

