// API module for path: /accounts/{account_id}/mnm/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_network_monitoring_configuration_list_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/config");
    client.get(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_configuration_create_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/config");
    client.post(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_configuration_update_an_entire_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/config");
    client.put(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_configuration_delete_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/config");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_network_monitoring_configuration_update_account_configuration_fields(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/config");
    client.patch(&url).send().await?.json().await
}

