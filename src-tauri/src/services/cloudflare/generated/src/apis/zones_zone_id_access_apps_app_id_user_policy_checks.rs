// API module for path: /zones/{zone_id}/access/apps/{app_id}/user_policy_checks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_applications_test_access_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/user_policy_checks");
    client.get(&url).send().await?.json().await
}

