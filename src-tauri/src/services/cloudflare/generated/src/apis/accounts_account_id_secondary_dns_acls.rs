// API module for path: /accounts/{account_id}/secondary_dns/acls

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_acl)_list_ac_ls(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/acls");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_acl)_create_acl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secondary_dns/acls");
    client.post(&url).send().await?.json().await
}

