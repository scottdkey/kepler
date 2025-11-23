// API module for path: /accounts/{account_id}/intel/domain-history

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn domain_history_get_domain_history(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/domain-history");
    client.get(&url).send().await?.json().await
}

