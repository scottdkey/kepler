// API module for path: /accounts/{account_id}/zt_risk_scoring/integrations/{integration_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_zt_risk_score_integration_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/integrations/{integration_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_zt_risk_score_integration_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/integrations/{integration_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dlp_zt_risk_score_integration_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/integrations/{integration_id}");
    client.delete(&url).send().await?.json().await
}

