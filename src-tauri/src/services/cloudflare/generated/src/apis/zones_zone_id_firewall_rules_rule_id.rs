// API module for path: /zones/{zone_id}/firewall/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn firewall_rules_get_a_firewall_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn firewall_rules_update_a_firewall_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules/{rule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn firewall_rules_delete_a_firewall_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn firewall_rules_update_priority_of_a_firewall_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules/{rule_id}");
    client.patch(&url).send().await?.json().await
}

