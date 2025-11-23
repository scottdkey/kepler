// API module for path: /zones/{zone_id}/firewall/waf/packages/{package_id}/groups/{group_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_rule_groups_get_a_waf_rule_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/packages/{package_id}/groups/{group_id}");
    client.get(&url).send().await?.json().await
}

pub async fn waf_rule_groups_update_a_waf_rule_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/packages/{package_id}/groups/{group_id}");
    client.patch(&url).send().await?.json().await
}

