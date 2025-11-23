// API module for path: /zones/{zone_id}/firewall/waf/overrides

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_overrides_list_waf_overrides(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/overrides");
    client.get(&url).send().await?.json().await
}

pub async fn waf_overrides_create_a_waf_override(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/overrides");
    client.post(&url).send().await?.json().await
}

