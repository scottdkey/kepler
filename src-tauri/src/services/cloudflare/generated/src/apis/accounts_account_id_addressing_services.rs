// API module for path: /accounts/{account_id}/addressing/services

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_service_bindings_list_services(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/services");
    client.get(&url).send().await?.json().await
}

