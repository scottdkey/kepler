// API module for path: /zones/{zone_id}/web3/hostnames/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web3_hostname_web3_hostname_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn web3_hostname_delete_web3_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}");
    client.delete(&url).send().await?.json().await
}

pub async fn web3_hostname_edit_web3_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames/{identifier}");
    client.patch(&url).send().await?.json().await
}

