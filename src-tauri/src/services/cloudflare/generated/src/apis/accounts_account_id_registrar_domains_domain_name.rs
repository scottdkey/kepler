// API module for path: /accounts/{account_id}/registrar/domains/{domain_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn registrar_domains_get_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/registrar/domains/{domain_name}");
    client.get(&url).send().await?.json().await
}

pub async fn registrar_domains_update_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/registrar/domains/{domain_name}");
    client.put(&url).send().await?.json().await
}

