// API module for path: /radar/bgp/ips/timeseries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_ips_timeseries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/ips/timeseries");
    client.get(&url).send().await?.json().await
}

