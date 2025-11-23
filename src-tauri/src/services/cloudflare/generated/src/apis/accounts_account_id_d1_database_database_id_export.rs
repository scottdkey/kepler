// API module for path: /accounts/{account_id}/d1/database/{database_id}/export

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_d1_export_database(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database/{database_id}/export");
    client.post(&url).send().await?.json().await
}

