// API module for path: /accounts/{account_id}/workflows/{workflow_name}/versions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_list_workflow_versions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/versions");
    client.get(&url).send().await?.json().await
}

