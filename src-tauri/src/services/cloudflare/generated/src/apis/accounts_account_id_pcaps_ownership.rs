// API module for path: /accounts/{account_id}/pcaps/ownership

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_pcap_collection_list_pca_ps_bucket_ownership(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pcaps/ownership");
    client.get(&url).send().await?.json().await
}

pub async fn magic_pcap_collection_add_buckets_for_full_packet_captures(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pcaps/ownership");
    client.post(&url).send().await?.json().await
}

