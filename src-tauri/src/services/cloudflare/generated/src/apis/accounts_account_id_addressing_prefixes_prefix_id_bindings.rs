// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/bindings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_service_bindings_list_service_bindings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bindings");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_service_bindings_create_service_binding(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bindings");
    client.post(&url).send().await?.json().await
}

