// API module for path: /zones/{zone_id}/firewall/lockdowns/{lock_downs_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_lockdown_get_a_zone_lockdown_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/lockdowns/{lock_downs_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zone_lockdown_update_a_zone_lockdown_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/lockdowns/{lock_downs_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zone_lockdown_delete_a_zone_lockdown_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/lockdowns/{lock_downs_id}");
    client.delete(&url).send().await?.json().await
}

