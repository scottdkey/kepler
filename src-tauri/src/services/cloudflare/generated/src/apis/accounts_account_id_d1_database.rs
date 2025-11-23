// API module for path: /accounts/{account_id}/d1/database

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_d1_list_databases(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_d1_create_database(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database");
    client.post(&url).send().await?.json().await
}

