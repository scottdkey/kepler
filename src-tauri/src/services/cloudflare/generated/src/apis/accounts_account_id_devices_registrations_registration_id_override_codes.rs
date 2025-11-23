// API module for path: /accounts/{account_id}/devices/registrations/{registration_id}/override_codes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_registration_override_codes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/registrations/{registration_id}/override_codes");
    client.get(&url).send().await?.json().await
}

