// API module for path: /accounts/{account_id}/registrar/domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn registrar_domains_list_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/registrar/domains");
    client.get(&url).send().await?.json().await
}

