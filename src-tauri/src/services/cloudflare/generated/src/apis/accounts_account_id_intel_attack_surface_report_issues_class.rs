// API module for path: /accounts/{account_id}/intel/attack-surface-report/issues/class

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_security_center_issue_counts_by_class(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/attack-surface-report/issues/class");
    client.get(&url).send().await?.json().await
}

