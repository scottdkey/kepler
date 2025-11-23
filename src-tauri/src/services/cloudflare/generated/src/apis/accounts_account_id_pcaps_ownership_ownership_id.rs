// API module for path: /accounts/{account_id}/pcaps/ownership/{ownership_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_pcap_collection_delete_buckets_for_full_packet_captures(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pcaps/ownership/{ownership_id}");
    client.delete(&url).send().await?.json().await
}

