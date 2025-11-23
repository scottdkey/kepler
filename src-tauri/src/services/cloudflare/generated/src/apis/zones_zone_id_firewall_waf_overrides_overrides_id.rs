// API module for path: /zones/{zone_id}/firewall/waf/overrides/{overrides_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_overrides_get_a_waf_override(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/overrides/{overrides_id}");
    client.get(&url).send().await?.json().await
}

pub async fn waf_overrides_update_waf_override(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/overrides/{overrides_id}");
    client.put(&url).send().await?.json().await
}

pub async fn waf_overrides_delete_a_waf_override(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/overrides/{overrides_id}");
    client.delete(&url).send().await?.json().await
}

