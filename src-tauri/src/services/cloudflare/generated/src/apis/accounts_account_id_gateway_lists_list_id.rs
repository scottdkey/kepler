// API module for path: /accounts/{account_id}/gateway/lists/{list_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_lists_zero_trust_list_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists/{list_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_lists_update_zero_trust_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists/{list_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zero_trust_lists_delete_zero_trust_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists/{list_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn zero_trust_lists_patch_zero_trust_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists/{list_id}");
    client.patch(&url).send().await?.json().await
}

