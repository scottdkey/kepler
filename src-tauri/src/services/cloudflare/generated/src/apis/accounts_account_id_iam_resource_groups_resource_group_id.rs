// API module for path: /accounts/{account_id}/iam/resource_groups/{resource_group_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_resource_group_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/resource_groups/{resource_group_id}");
    client.get(&url).send().await?.json().await
}

pub async fn account_resource_group_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/resource_groups/{resource_group_id}");
    client.put(&url).send().await?.json().await
}

pub async fn account_resource_group_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/resource_groups/{resource_group_id}");
    client.delete(&url).send().await?.json().await
}

