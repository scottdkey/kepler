// API module for path: /accounts/{account_id}/workers/domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_domain_list_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/domains");
    client.get(&url).send().await?.json().await
}

pub async fn worker_domain_attach_to_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/domains");
    client.put(&url).send().await?.json().await
}

