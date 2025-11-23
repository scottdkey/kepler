// API module for path: /accounts/{account_id}/intel/indicator-feeds/permissions/view

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_indicator_feeds_view_permissions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds/permissions/view");
    client.get(&url).send().await?.json().await
}

