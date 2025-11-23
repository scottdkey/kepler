// API module for path: /accounts/{account_id}/email/routing/addresses/{destination_address_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_destination_addresses_get_a_destination_address(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email/routing/addresses/{destination_address_identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn email_routing_destination_addresses_delete_destination_address(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email/routing/addresses/{destination_address_identifier}");
    client.delete(&url).send().await?.json().await
}

