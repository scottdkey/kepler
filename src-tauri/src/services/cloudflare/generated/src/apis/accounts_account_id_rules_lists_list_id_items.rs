// API module for path: /accounts/{account_id}/rules/lists/{list_id}/items

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn lists_get_list_items(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists/{list_id}/items");
    client.get(&url).send().await?.json().await
}

pub async fn lists_create_list_items(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists/{list_id}/items");
    client.post(&url).send().await?.json().await
}

pub async fn lists_update_all_list_items(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists/{list_id}/items");
    client.put(&url).send().await?.json().await
}

pub async fn lists_delete_list_items(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rules/lists/{list_id}/items");
    client.delete(&url).send().await?.json().await
}

