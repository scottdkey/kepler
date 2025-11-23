// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/filters/{filter_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getTcpFlowProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/filters/{filter_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteTcpFlowProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/filters/{filter_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn updateTcpFlowProtectionFilter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/filters/{filter_id}");
    client.patch(&url).send().await?.json().await
}

