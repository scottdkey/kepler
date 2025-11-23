// API module for path: /radar/email/routing/summary/spf

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_email_routing_summary_by_spf(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/email/routing/summary/spf");
    client.get(&url).send().await?.json().await
}

