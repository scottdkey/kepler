// API module for path: /accounts/{account_id}/mnm/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_network_monitoring_rules_list_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules");
    client.get(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_rules_create_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules");
    client.post(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_rules_update_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/rules");
    client.put(&url).send().await?.json().await
}

