// API module for path: /accounts/{account_id}/r2-catalog/{bucket_name}/namespaces

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_namespaces(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2-catalog/{bucket_name}/namespaces");
    client.get(&url).send().await?.json().await
}

