// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listTcpFlowProtectionRulesForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/rules");
    client.get(&url).send().await?.json().await
}

pub async fn createTcpFlowProtectionRule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/rules");
    client.post(&url).send().await?.json().await
}

pub async fn deleteTcpFlowProtectionRulesForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_flow_protection/rules");
    client.delete(&url).send().await?.json().await
}

