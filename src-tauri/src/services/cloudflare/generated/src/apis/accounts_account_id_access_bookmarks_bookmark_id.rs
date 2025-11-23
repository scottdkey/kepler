// API module for path: /accounts/{account_id}/access/bookmarks/{bookmark_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_bookmark_applications_(_deprecated)_get_a_bookmark_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/bookmarks/{bookmark_id}");
    client.get(&url).send().await?.json().await
}

pub async fn access_bookmark_applications_(_deprecated)_create_a_bookmark_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/bookmarks/{bookmark_id}");
    client.post(&url).send().await?.json().await
}

pub async fn access_bookmark_applications_(_deprecated)_update_a_bookmark_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/bookmarks/{bookmark_id}");
    client.put(&url).send().await?.json().await
}

pub async fn access_bookmark_applications_(_deprecated)_delete_a_bookmark_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/bookmarks/{bookmark_id}");
    client.delete(&url).send().await?.json().await
}

