// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes/bulk

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn bulkCreatePrefixes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes/bulk");
    client.post(&url).send().await?.json().await
}

