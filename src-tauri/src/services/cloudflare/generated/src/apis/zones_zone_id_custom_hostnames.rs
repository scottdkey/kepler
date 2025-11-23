// API module for path: /zones/{zone_id}/custom_hostnames

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_hostname_for_a_zone_list_custom_hostnames(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames");
    client.get(&url).send().await?.json().await
}

pub async fn custom_hostname_for_a_zone_create_custom_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames");
    client.post(&url).send().await?.json().await
}

