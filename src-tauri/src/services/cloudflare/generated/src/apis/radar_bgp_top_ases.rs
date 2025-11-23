// API module for path: /radar/bgp/top/ases

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_top_ases(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/top/ases");
    client.get(&url).send().await?.json().await
}

