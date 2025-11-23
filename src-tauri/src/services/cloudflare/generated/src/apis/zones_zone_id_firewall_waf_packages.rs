// API module for path: /zones/{zone_id}/firewall/waf/packages

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_packages_list_waf_packages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/packages");
    client.get(&url).send().await?.json().await
}

