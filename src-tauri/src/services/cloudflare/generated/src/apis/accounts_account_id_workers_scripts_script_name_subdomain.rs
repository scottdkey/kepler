// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/subdomain

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_get_subdomain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/subdomain");
    client.get(&url).send().await?.json().await
}

pub async fn worker_script_post_subdomain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/subdomain");
    client.post(&url).send().await?.json().await
}

pub async fn worker_script_delete_subdomain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/subdomain");
    client.delete(&url).send().await?.json().await
}

