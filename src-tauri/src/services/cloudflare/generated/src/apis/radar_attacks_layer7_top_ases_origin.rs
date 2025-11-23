// API module for path: /radar/attacks/layer7/top/ases/origin

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer7_top_origin_as(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer7/top/ases/origin");
    client.get(&url).send().await?.json().await
}

