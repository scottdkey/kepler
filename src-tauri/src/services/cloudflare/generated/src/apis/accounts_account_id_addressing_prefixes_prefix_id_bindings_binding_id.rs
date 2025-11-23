// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/bindings/{binding_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_service_bindings_get_service_binding(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bindings/{binding_id}");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_service_bindings_delete_service_binding(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bindings/{binding_id}");
    client.delete(&url).send().await?.json().await
}

