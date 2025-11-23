// API module for path: /accounts/{account_id}/botnet_feed/asn/{asn_id}/day_report

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn botnet_threat_feed_get_day_report(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/botnet_feed/asn/{asn_id}/day_report");
    client.get(&url).send().await?.json().await
}

