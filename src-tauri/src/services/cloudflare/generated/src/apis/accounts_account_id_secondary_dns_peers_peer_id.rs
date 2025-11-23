// API module for path: /accounts/{account_id}/secondary_dns/peers/{peer_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_peer)_peer_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/peers/{peer_id}");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_peer)_update_peer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/peers/{peer_id}");
    client.put(&url).send().await?.json().await
}

pub async fn secondary_dns_(_peer)_delete_peer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/peers/{peer_id}");
    client.delete(&url).send().await?.json().await
}

