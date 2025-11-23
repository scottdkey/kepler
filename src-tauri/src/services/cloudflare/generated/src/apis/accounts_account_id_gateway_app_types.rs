// API module for path: /accounts/{account_id}/gateway/app_types

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_application_and_application_type_mappings_list_application_and_application_type_mappings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/app_types");
    client.get(&url).send().await?.json().await
}

