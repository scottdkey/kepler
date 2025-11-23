// API module for path: /accounts/{account_id}/rulesets/phases/{ruleset_phase}/entrypoint/versions/{ruleset_version}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAccountEntrypointRulesetVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rulesets/phases/{ruleset_phase}/entrypoint/versions/{ruleset_version}");
    client.get(&url).send().await?.json().await
}

