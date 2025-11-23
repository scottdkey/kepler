// API module for path: /organizations/{organization_id}/shares

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn organization_shares_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/shares");
    client.get(&url).send().await?.json().await
}

