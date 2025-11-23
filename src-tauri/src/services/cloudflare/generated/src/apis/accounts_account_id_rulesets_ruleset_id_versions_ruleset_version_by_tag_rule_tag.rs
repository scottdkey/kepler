// API module for path: /accounts/{account_id}/rulesets/{ruleset_id}/versions/{ruleset_version}/by_tag/{rule_tag}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listAccountRulesetVersionRulesByTag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/{ruleset_id}/versions/{ruleset_version}/by_tag/{rule_tag}");
    client.get(&url).send().await?.json().await
}

