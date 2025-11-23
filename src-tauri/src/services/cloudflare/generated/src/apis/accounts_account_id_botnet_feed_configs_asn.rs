// API module for path: /accounts/{account_id}/botnet_feed/configs/asn

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn botnet_threat_feed_list_asn(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/botnet_feed/configs/asn");
    client.get(&url).send().await?.json().await
}

