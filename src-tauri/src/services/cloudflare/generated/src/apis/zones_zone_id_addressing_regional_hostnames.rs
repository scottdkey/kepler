// API module for path: /zones/{zone_id}/addressing/regional_hostnames

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dls_account_regional_hostnames_account_list_hostnames(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/addressing/regional_hostnames");
    client.get(&url).send().await?.json().await
}

pub async fn dls_account_regional_hostnames_account_create_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/addressing/regional_hostnames");
    client.post(&url).send().await?.json().await
}

