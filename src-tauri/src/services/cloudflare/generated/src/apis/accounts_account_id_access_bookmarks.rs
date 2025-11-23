// API module for path: /accounts/{account_id}/access/bookmarks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_bookmark_applications_(_deprecated)_list_bookmark_applications(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/bookmarks");
    client.get(&url).send().await?.json().await
}

