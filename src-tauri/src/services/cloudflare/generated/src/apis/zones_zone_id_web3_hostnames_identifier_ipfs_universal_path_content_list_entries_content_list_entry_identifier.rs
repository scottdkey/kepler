// API module for path: /zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries/{content_list_entry_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web3_hostname_ipfs_universal_path_gateway_content_list_entry_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries/{content_list_entry_identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn web3_hostname_edit_ipfs_universal_path_gateway_content_list_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries/{content_list_entry_identifier}");
    client.put(&url).send().await?.json().await
}

pub async fn web3_hostname_delete_ipfs_universal_path_gateway_content_list_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}/ipfs_universal_path/content_list/entries/{content_list_entry_identifier}");
    client.delete(&url).send().await?.json().await
}

