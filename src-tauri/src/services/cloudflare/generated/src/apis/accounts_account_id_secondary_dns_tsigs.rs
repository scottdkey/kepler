// API module for path: /accounts/{account_id}/secondary_dns/tsigs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_tsig)_list_tsi_gs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/tsigs");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_tsig)_create_tsig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/tsigs");
    client.post(&url).send().await?.json().await
}

