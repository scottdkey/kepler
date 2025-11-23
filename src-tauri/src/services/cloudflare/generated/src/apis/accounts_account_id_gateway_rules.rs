// API module for path: /accounts/{account_id}/gateway/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_rules_list_zero_trust_gateway_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_rules_create_zero_trust_gateway_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules");
    client.post(&url).send().await?.json().await
}

