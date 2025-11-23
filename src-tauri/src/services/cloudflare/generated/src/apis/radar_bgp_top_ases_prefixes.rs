// API module for path: /radar/bgp/top/ases/prefixes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_top_asns_by_prefixes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/top/ases/prefixes");
    client.get(&url).send().await?.json().await
}

