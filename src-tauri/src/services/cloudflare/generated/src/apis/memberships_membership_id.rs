// API module for path: /memberships/{membership_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user'_s_account_memberships_membership_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/memberships/{membership_id}");
    client.get(&url).send().await?.json().await
}

pub async fn user'_s_account_memberships_update_membership(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/memberships/{membership_id}");
    client.put(&url).send().await?.json().await
}

pub async fn user'_s_account_memberships_delete_membership(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/memberships/{membership_id}");
    client.delete(&url).send().await?.json().await
}

