// API module for path: /radar/bgp/routes/moas

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_pfx2as_moas(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/routes/moas");
    client.get(&url).send().await?.json().await
}

