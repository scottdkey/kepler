// API module for path: /accounts/{account_id}/workflows/{workflow_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_get_workflow_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}");
    client.get(&url).send().await?.json().await
}

pub async fn wor_create_or_modify_workflow(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}");
    client.put(&url).send().await?.json().await
}

pub async fn wor_delete_workflow(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}");
    client.delete(&url).send().await?.json().await
}

