// API module for path: /zones/{zone_id}/firewall/waf/packages/{package_id}/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_rules_list_waf_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/waf/packages/{package_id}/rules");
    client.get(&url).send().await?.json().await
}

