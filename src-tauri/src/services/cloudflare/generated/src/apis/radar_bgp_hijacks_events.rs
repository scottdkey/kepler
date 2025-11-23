// API module for path: /radar/bgp/hijacks/events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bgp_hijacks_events(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bgp/hijacks/events");
    client.get(&url).send().await?.json().await
}

