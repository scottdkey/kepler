// API module for path: /accounts/{account_id}/workers/domains/{domain_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_domain_get_a_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/domains/{domain_id}");
    client.get(&url).send().await?.json().await
}

pub async fn worker_domain_detach_from_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/domains/{domain_id}");
    client.delete(&url).send().await?.json().await
}

