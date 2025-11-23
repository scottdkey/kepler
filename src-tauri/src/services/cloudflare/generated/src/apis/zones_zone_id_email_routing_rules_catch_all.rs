// API module for path: /zones/{zone_id}/email/routing/rules/catch_all

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_routing_rules_get_catch_all_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules/catch_all");
    client.get(&url).send().await?.json().await
}

pub async fn email_routing_routing_rules_update_catch_all_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/rules/catch_all");
    client.put(&url).send().await?.json().await
}

