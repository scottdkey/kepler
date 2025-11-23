// API module for path: /accounts/{account_id}/dns_settings/views/{view_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_views_for_an_account_get_internal_dns_view(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_settings/views/{view_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dns_views_for_an_account_delete_internal_dns_view(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_settings/views/{view_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn dns_views_for_an_account_update_internal_dns_view(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_settings/views/{view_id}");
    client.patch(&url).send().await?.json().await
}

