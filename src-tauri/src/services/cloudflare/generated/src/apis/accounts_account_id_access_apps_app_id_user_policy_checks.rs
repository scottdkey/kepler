// API module for path: /accounts/{account_id}/access/apps/{app_id}/user_policy_checks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_applications_test_access_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}/user_policy_checks");
    client.get(&url).send().await?.json().await
}

