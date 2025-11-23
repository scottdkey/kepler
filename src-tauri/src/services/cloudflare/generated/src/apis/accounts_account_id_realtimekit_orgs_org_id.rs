// API module for path: /accounts/{account_id}/realtimekit/orgs/{org_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getOrg(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtimekit/orgs/{org_id}");
    client.get(&url).send().await?.json().await
}

pub async fn editOrg(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtimekit/orgs/{org_id}");
    client.patch(&url).send().await?.json().await
}

