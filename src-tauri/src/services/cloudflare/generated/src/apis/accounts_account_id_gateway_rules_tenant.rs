// API module for path: /accounts/{account_id}/gateway/rules/tenant

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_rules_list_zero_trust_gateway_rules_tenant(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/rules/tenant");
    client.get(&url).send().await?.json().await
}

