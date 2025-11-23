// API module for path: /zones/{zone_id}/firewall/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn firewall_rules_list_firewall_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules");
    client.get(&url).send().await?.json().await
}

pub async fn firewall_rules_create_firewall_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules");
    client.post(&url).send().await?.json().await
}

pub async fn firewall_rules_update_firewall_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules");
    client.put(&url).send().await?.json().await
}

pub async fn firewall_rules_delete_firewall_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules");
    client.delete(&url).send().await?.json().await
}

pub async fn firewall_rules_update_priority_of_firewall_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/rules");
    client.patch(&url).send().await?.json().await
}

