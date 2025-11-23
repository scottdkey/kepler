// API module for path: /accounts/{account_id}/rum/v2/{ruleset_id}/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web_analytics_list_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/v2/{ruleset_id}/rules");
    client.get(&url).send().await?.json().await
}

pub async fn web_analytics_modify_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/v2/{ruleset_id}/rules");
    client.post(&url).send().await?.json().await
}

