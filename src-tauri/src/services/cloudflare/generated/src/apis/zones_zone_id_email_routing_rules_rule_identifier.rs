// API module for path: /zones/{zone_id}/email/routing/rules/{rule_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_routing_rules_get_routing_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules/{rule_identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn email_routing_routing_rules_update_routing_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules/{rule_identifier}");
    client.put(&url).send().await?.json().await
}

pub async fn email_routing_routing_rules_delete_routing_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules/{rule_identifier}");
    client.delete(&url).send().await?.json().await
}

