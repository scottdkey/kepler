// API module for path: /zones/{zone_id}/speed_api/pages/{url}/tests

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn speed_list_test_history(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/pages/{url}/tests");
    client.get(&url).send().await?.json().await
}

pub async fn speed_create_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/pages/{url}/tests");
    client.post(&url).send().await?.json().await
}

pub async fn speed_delete_tests(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/pages/{url}/tests");
    client.delete(&url).send().await?.json().await
}

