// API module for path: /zones/{zone_id}/web3/hostnames

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web3_hostname_list_web3_hostnames(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames");
    client.get(&url).send().await?.json().await
}

pub async fn web3_hostname_create_web3_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/web3/hostnames");
    client.post(&url).send().await?.json().await
}

