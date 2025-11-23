// API module for path: /ldap/check

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn LDAPCheck(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/ldap/check");
    client.post(&url).send().await?.json().await
}

