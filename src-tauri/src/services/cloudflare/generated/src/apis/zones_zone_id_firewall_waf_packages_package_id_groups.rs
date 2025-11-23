// API module for path: /zones/{zone_id}/firewall/waf/packages/{package_id}/groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_rule_groups_list_waf_rule_groups(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/packages/{package_id}/groups");
    client.get(&url).send().await?.json().await
}

