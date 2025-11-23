// API module for path: /radar/bgp/routes/ases

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_routes_asns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/routes/ases");
    client.get(&url).send().await?.json().await
}

