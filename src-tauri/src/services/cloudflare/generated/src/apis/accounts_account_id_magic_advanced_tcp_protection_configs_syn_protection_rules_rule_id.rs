// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getSynProtectionRule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteSynProtectionRule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn updateSynProtectionRule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/syn_protection/rules/{rule_id}");
    client.patch(&url).send().await?.json().await
}

