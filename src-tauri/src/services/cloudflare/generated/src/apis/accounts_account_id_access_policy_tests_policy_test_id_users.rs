// API module for path: /accounts/{account_id}/access/policy-tests/{policy_test_id}/users

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_policy_tests_get_a_user_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/policy-tests/{policy_test_id}/users");
    client.get(&url).send().await?.json().await
}

