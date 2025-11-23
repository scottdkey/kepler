// API module for path: /zones/{zone_id}/email/routing/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_routing_rules_list_routing_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules");
    client.get(&url).send().await?.json().await
}

pub async fn email_routing_routing_rules_create_routing_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules");
    client.post(&url).send().await?.json().await
}

