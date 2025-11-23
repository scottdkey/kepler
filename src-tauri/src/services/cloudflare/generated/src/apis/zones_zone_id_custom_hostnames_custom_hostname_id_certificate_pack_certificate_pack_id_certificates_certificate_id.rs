// API module for path: /zones/{zone_id}/custom_hostnames/{custom_hostname_id}/certificate_pack/{certificate_pack_id}/certificates/{certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_hostname_for_a_zone_edit_custom_certificate_custom_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/{custom_hostname_id}/certificate_pack/{certificate_pack_id}/certificates/{certificate_id}");
    client.put(&url).send().await?.json().await
}

pub async fn custom_hostname_for_a_zone_delete_single_certificate_and_key_in_a_custom_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/{custom_hostname_id}/certificate_pack/{certificate_pack_id}/certificates/{certificate_id}");
    client.delete(&url).send().await?.json().await
}

