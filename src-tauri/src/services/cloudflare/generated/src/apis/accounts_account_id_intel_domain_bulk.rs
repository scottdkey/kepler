// API module for path: /accounts/{account_id}/intel/domain/bulk

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn domain_intelligence_get_multiple_domain_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/domain/bulk");
    client.get(&url).send().await?.json().await
}

