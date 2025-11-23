// API module for path: /accounts/{account_id}/mnm/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_network_monitoring_rules_get_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_rules_delete_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_rules_update_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules/{rule_id}");
    client.patch(&url).send().await?.json().await
}

