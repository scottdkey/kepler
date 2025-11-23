// API module for path: /radar/quality/speed/top/locations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_quality_speed_top_locations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/quality/speed/top/locations");
    client.get(&url).send().await?.json().await
}

