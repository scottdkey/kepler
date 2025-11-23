// API module for path: /zones/{zone_id}/certificate_authorities/hostname_associations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn client_certificate_for_a_zone_list_hostname_associations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/certificate_authorities/hostname_associations");
    client.get(&url).send().await?.json().await
}

pub async fn client_certificate_for_a_zone_put_hostname_associations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/certificate_authorities/hostname_associations");
    client.put(&url).send().await?.json().await
}

