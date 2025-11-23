// API module for path: /accounts/{account_id}/mnm/rules/{rule_id}/advertisement

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_network_monitoring_rules_update_advertisement_for_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules/{rule_id}/advertisement");
    client.patch(&url).send().await?.json().await
}

