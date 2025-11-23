// API module for path: /accounts/{account_id}/access/policy-tests

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_policy_tests(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/policy-tests");
    client.post(&url).send().await?.json().await
}

