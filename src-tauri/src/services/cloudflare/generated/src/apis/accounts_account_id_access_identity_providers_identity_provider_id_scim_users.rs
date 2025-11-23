// API module for path: /accounts/{account_id}/access/identity_providers/{identity_provider_id}/scim/users

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_identity_providers_list_scim_user_resources(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/identity_providers/{identity_provider_id}/scim/users");
    client.get(&url).send().await?.json().await
}

