// API module for path: /accounts/{account_id}/zt_risk_scoring/integrations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_zt_risk_score_integration_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/integrations");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_zt_risk_score_integration_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/integrations");
    client.post(&url).send().await?.json().await
}

