// API module for path: /accounts/{account_id}/dex/traceroute-tests/{test_id}/percentiles

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dex_endpoints_traceroute_test_percentiles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/traceroute-tests/{test_id}/percentiles");
    client.get(&url).send().await?.json().await
}

