// API module for path: /accounts/{account_id}/access/organizations/revoke_user

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_organization_revoke_all_access_tokens_for_a_user(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/organizations/revoke_user");
    client.post(&url).send().await?.json().await
}

