// API module for path: /accounts/{account_id}/workflows/{workflow_name}/instances

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_list_workflow_instances(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/instances");
    client.get(&url).send().await?.json().await
}

pub async fn wor_create_new_workflow_instance(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/instances");
    client.post(&url).send().await?.json().await
}

