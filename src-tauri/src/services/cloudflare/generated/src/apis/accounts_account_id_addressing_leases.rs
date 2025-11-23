// API module for path: /accounts/{account_id}/addressing/leases

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_list_leases(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/leases");
    client.get(&url).send().await?.json().await
}

