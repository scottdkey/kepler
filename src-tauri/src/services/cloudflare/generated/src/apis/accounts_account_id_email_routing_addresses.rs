// API module for path: /accounts/{account_id}/email/routing/addresses

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_destination_addresses_list_destination_addresses(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email/routing/addresses");
    client.get(&url).send().await?.json().await
}

pub async fn email_routing_destination_addresses_create_a_destination_address(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email/routing/addresses");
    client.post(&url).send().await?.json().await
}

