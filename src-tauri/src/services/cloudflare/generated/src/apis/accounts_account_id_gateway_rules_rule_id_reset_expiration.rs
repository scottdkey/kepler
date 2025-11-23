// API module for path: /accounts/{account_id}/gateway/rules/{rule_id}/reset_expiration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_rules_reset_expiration_zero_trust_gateway_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules/{rule_id}/reset_expiration");
    client.post(&url).send().await?.json().await
}

