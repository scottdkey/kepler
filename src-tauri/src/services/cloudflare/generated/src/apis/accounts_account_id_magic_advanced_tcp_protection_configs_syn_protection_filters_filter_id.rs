// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters/{filter_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getSynProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters/{filter_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteSynProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters/{filter_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn updateSynProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters/{filter_id}");
    client.patch(&url).send().await?.json().await
}

