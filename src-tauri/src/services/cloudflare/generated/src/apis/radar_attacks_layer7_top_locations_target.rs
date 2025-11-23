// API module for path: /radar/attacks/layer7/top/locations/target

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer7_top_target_location(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer7/top/locations/target");
    client.get(&url).send().await?.json().await
}

