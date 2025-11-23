// API module for path: /accounts/{account_id}/gateway/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_rules_zero_trust_gateway_rule_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_rules_update_zero_trust_gateway_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules/{rule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_rules_delete_zero_trust_gateway_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

