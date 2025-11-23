// API module for path: /zones/{zone_id}/firewall/ua_rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_agent_blocking_rules_list_user_agent_blocking_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/ua_rules");
    client.get(&url).send().await?.json().await
}

pub async fn user_agent_blocking_rules_create_a_user_agent_blocking_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/firewall/ua_rules");
    client.post(&url).send().await?.json().await
}

