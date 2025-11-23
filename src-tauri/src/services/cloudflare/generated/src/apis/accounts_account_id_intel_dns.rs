// API module for path: /accounts/{account_id}/intel/dns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn passive_dns_by_ip_get_passive_dns_by_ip(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/dns");
    client.get(&url).send().await?.json().await
}

