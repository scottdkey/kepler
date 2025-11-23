// API module for path: /accounts/{account_id}/rules/lists/bulk_operations/{operation_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn lists_get_bulk_operation_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists/bulk_operations/{operation_id}");
    client.get(&url).send().await?.json().await
}

