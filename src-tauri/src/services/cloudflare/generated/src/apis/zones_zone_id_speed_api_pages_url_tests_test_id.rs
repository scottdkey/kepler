// API module for path: /zones/{zone_id}/speed_api/pages/{url}/tests/{test_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn speed_get_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/pages/{url}/tests/{test_id}");
    client.get(&url).send().await?.json().await
}

