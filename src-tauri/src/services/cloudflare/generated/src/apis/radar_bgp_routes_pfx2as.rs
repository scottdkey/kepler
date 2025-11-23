// API module for path: /radar/bgp/routes/pfx2as

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_pfx2as(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/routes/pfx2as");
    client.get(&url).send().await?.json().await
}

