// API module for path: /zones/{zone_id}/available_rate_plans

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_rate_plan_list_available_rate_plans(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/available_rate_plans");
    client.get(&url).send().await?.json().await
}

