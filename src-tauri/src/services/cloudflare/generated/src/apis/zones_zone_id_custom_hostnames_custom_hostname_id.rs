// API module for path: /zones/{zone_id}/custom_hostnames/{custom_hostname_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_hostname_for_a_zone_custom_hostname_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/{custom_hostname_id}");
    client.get(&url).send().await?.json().await
}

pub async fn custom_hostname_for_a_zone_delete_custom_hostname_(_and_any_issued_ssl_certificates)(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/{custom_hostname_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn custom_hostname_for_a_zone_edit_custom_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/{custom_hostname_id}");
    client.patch(&url).send().await?.json().await
}

