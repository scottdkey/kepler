// API module for path: /accounts/{account_id}/rulesets/{ruleset_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAccountRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/{ruleset_id}");
    client.get(&url).send().await?.json().await
}

pub async fn updateAccountRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/{ruleset_id}");
    client.put(&url).send().await?.json().await
}

pub async fn deleteAccountRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/{ruleset_id}");
    client.delete(&url).send().await?.json().await
}

