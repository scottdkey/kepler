// API module for path: /accounts/{account_id}/rum/site_info/{site_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web_analytics_get_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/site_info/{site_id}");
    client.get(&url).send().await?.json().await
}

pub async fn web_analytics_update_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/site_info/{site_id}");
    client.put(&url).send().await?.json().await
}

pub async fn web_analytics_delete_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/site_info/{site_id}");
    client.delete(&url).send().await?.json().await
}

