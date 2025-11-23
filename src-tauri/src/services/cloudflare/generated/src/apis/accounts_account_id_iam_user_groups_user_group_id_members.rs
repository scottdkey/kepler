// API module for path: /accounts/{account_id}/iam/user_groups/{user_group_id}/members

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_user_group_member_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/user_groups/{user_group_id}/members");
    client.get(&url).send().await?.json().await
}

pub async fn account_user_group_member_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/user_groups/{user_group_id}/members");
    client.post(&url).send().await?.json().await
}

pub async fn account_user_group_members_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/iam/user_groups/{user_group_id}/members");
    client.put(&url).send().await?.json().await
}

