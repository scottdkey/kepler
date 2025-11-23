// API module for path: /accounts/{account_id}/pcaps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_pcap_collection_list_packet_capture_requests(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pcaps");
    client.get(&url).send().await?.json().await
}

pub async fn magic_pcap_collection_create_pcap_request(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pcaps");
    client.post(&url).send().await?.json().await
}

