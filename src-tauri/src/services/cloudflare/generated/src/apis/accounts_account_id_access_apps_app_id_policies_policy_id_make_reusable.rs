// API module for path: /accounts/{account_id}/access/apps/{app_id}/policies/{policy_id}/make_reusable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_policies_convert_reusable(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}/policies/{policy_id}/make_reusable");
    client.put(&url).send().await?.json().await
}

