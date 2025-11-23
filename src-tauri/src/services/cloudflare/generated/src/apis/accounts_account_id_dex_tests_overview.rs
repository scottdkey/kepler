// API module for path: /accounts/{account_id}/dex/tests/overview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dex_endpoints_list_tests_overview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/tests/overview");
    client.get(&url).send().await?.json().await
}

