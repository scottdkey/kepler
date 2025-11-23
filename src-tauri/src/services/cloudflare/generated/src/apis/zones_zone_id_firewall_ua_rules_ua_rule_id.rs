// API module for path: /zones/{zone_id}/firewall/ua_rules/{ua_rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_agent_blocking_rules_get_a_user_agent_blocking_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/ua_rules/{ua_rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn user_agent_blocking_rules_update_a_user_agent_blocking_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/ua_rules/{ua_rule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn user_agent_blocking_rules_delete_a_user_agent_blocking_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/ua_rules/{ua_rule_id}");
    client.delete(&url).send().await?.json().await
}

