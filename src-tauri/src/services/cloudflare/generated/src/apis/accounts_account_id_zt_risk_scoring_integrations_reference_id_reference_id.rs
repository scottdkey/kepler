// API module for path: /accounts/{account_id}/zt_risk_scoring/integrations/reference_id/{reference_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_zt_risk_score_integration_get_by_reference_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/integrations/reference_id/{reference_id}");
    client.get(&url).send().await?.json().await
}

