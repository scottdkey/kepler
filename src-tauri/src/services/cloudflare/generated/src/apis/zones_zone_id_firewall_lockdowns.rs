// API module for path: /zones/{zone_id}/firewall/lockdowns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_lockdown_list_zone_lockdown_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/lockdowns");
    client.get(&url).send().await?.json().await
}

pub async fn zone_lockdown_create_a_zone_lockdown_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/lockdowns");
    client.post(&url).send().await?.json().await
}

