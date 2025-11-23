// API module for path: /accounts/{account_id}/r2-catalog/{bucket_name}/namespaces/{namespace}/tables

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_tables(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2-catalog/{bucket_name}/namespaces/{namespace}/tables");
    client.get(&url).send().await?.json().await
}

