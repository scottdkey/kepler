// API module for path: /zones/{zone_id}/subscription

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_subscription_zone_subscription_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/subscription");
    client.get(&url).send().await?.json().await
}

pub async fn zone_subscription_create_zone_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/subscription");
    client.post(&url).send().await?.json().await
}

pub async fn zone_subscription_update_zone_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/subscription");
    client.put(&url).send().await?.json().await
}

