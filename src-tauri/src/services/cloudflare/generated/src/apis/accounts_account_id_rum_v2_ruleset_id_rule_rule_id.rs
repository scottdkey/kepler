// API module for path: /accounts/{account_id}/rum/v2/{ruleset_id}/rule/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web_analytics_update_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/v2/{ruleset_id}/rule/{rule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn web_analytics_delete_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/v2/{ruleset_id}/rule/{rule_id}");
    client.delete(&url).send().await?.json().await
}

