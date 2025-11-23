// API module for path: /zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web3_hostname_list_ipfs_universal_path_gateway_content_list_entries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries");
    client.get(&url).send().await?.json().await
}

pub async fn web3_hostname_create_ipfs_universal_path_gateway_content_list_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries");
    client.post(&url).send().await?.json().await
}

