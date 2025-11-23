// API module for path: /radar/bgp/leaks/events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_route_leak_events(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/leaks/events");
    client.get(&url).send().await?.json().await
}

