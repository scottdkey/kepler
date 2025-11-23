// API module for path: /accounts/{account_id}/secondary_dns/peers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_peer)_list_peers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/peers");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_peer)_create_peer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/peers");
    client.post(&url).send().await?.json().await
}

