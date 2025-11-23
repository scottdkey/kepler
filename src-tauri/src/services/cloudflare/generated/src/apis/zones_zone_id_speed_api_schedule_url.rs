// API module for path: /zones/{zone_id}/speed_api/schedule/{url}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn speed_get_scheduled_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/schedule/{url}");
    client.get(&url).send().await?.json().await
}

pub async fn speed_create_scheduled_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/schedule/{url}");
    client.post(&url).send().await?.json().await
}

pub async fn speed_delete_test_schedule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/schedule/{url}");
    client.delete(&url).send().await?.json().await
}

