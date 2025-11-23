// API module for path: /accounts/{account_id}/abuse-reports/{report_id}/mitigations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ListMitigations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/abuse-reports/{report_id}/mitigations");
    client.get(&url).send().await?.json().await
}

