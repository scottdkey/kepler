// API module for path: /zones/{zone_id}/activation_check

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn put_zones_zone_id_activation_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/activation_check");
    client.put(&url).send().await?.json().await
}

