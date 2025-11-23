// API module for path: /accounts/{account_id}/rulesets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listAccountRulesets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets");
    client.get(&url).send().await?.json().await
}

pub async fn createAccountRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets");
    client.post(&url).send().await?.json().await
}

