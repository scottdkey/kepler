// API module for path: /accounts/{account_id}/cni/slots/{slot}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_slot(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/slots/{slot}");
    client.get(&url).send().await?.json().await
}

