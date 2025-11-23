// API module for path: /accounts/{account_id}/rulesets/phases/{ruleset_phase}/entrypoint

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAccountEntrypointRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/phases/{ruleset_phase}/entrypoint");
    client.get(&url).send().await?.json().await
}

pub async fn updateAccountEntrypointRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/phases/{ruleset_phase}/entrypoint");
    client.put(&url).send().await?.json().await
}

