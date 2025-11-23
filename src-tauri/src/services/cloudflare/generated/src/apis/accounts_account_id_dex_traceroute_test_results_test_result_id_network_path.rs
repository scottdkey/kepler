// API module for path: /accounts/{account_id}/dex/traceroute-test-results/{test_result_id}/network-path

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dex_endpoints_traceroute_test_result_network_path(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/traceroute-test-results/{test_result_id}/network-path");
    client.get(&url).send().await?.json().await
}

