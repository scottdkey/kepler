// API module for path: /accounts/{account_id}/workers/subdomain

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_subdomain_get_subdomain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/subdomain");
    client.get(&url).send().await?.json().await
}

pub async fn worker_subdomain_create_subdomain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/subdomain");
    client.put(&url).send().await?.json().await
}

pub async fn worker_subdomain_delete_subdomain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/subdomain");
    client.delete(&url).send().await?.json().await
}

