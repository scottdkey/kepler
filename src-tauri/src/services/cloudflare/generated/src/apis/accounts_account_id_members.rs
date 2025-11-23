// API module for path: /accounts/{account_id}/members

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_members_list_members(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/members");
    client.get(&url).send().await?.json().await
}

pub async fn account_members_add_member(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/members");
    client.post(&url).send().await?.json().await
}

