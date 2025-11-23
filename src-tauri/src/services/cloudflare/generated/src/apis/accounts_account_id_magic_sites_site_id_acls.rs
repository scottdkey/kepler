// API module for path: /accounts/{account_id}/magic/sites/{site_id}/acls

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_acls_list_acls(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/acls");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_acls_create_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/acls");
    client.post(&url).send().await?.json().await
}

