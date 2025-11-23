// API module for path: /accounts/{account_id}/magic/sites/{site_id}/acls/{acl_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_acls_acl_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/acls/{acl_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_acls_update_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/acls/{acl_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_site_acls_delete_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/acls/{acl_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_site_acls_patch_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/acls/{acl_id}");
    client.patch(&url).send().await?.json().await
}

