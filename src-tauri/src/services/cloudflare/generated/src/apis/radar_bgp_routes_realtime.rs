// API module for path: /radar/bgp/routes/realtime

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_routes_realtime(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/routes/realtime");
    client.get(&url).send().await?.json().await
}

