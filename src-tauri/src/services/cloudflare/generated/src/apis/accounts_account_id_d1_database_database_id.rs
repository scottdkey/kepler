// API module for path: /accounts/{account_id}/d1/database/{database_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_d1_get_database(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database/{database_id}");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_d1_update_database(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database/{database_id}");
    client.put(&url).send().await?.json().await
}

pub async fn cloudflare_d1_delete_database(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database/{database_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn cloudflare_d1_update_partial_database(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/d1/database/{database_id}");
    client.patch(&url).send().await?.json().await
}

