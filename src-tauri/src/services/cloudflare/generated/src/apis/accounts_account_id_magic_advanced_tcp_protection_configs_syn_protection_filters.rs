// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listSynProtectionFiltersForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters");
    client.get(&url).send().await?.json().await
}

pub async fn createSynProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters");
    client.post(&url).send().await?.json().await
}

pub async fn deleteSynProtectionFiltersForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/filters");
    client.delete(&url).send().await?.json().await
}

