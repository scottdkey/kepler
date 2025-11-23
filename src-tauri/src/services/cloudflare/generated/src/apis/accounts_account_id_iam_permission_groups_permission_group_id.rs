// API module for path: /accounts/{account_id}/iam/permission_groups/{permission_group_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_permission_group_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/permission_groups/{permission_group_id}");
    client.get(&url).send().await?.json().await
}

