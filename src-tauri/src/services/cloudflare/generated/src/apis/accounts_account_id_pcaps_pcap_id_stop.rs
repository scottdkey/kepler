// API module for path: /accounts/{account_id}/pcaps/{pcap_id}/stop

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_pcap_collection_stop_full_pcap(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pcaps/{pcap_id}/stop");
    client.put(&url).send().await?.json().await
}

