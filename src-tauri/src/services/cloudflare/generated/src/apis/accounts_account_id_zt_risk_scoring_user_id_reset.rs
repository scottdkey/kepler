// API module for path: /accounts/{account_id}/zt_risk_scoring/{user_id}/reset

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_risk_score_reset_post(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/{user_id}/reset");
    client.post(&url).send().await?.json().await
}

