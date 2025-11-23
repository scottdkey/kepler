// API module for path: /accounts/{account_id}/mnm/config/full

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_network_monitoring_configuration_list_rules_and_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/config/full");
    client.get(&url).send().await?.json().await
}

