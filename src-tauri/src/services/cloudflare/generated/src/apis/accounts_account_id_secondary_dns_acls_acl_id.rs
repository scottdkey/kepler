// API module for path: /accounts/{account_id}/secondary_dns/acls/{acl_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_acl)_acl_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/acls/{acl_id}");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_acl)_update_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/acls/{acl_id}");
    client.put(&url).send().await?.json().await
}

pub async fn secondary_dns_(_acl)_delete_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/acls/{acl_id}");
    client.delete(&url).send().await?.json().await
}

