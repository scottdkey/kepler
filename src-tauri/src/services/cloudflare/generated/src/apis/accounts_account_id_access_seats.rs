// API module for path: /accounts/{account_id}/access/seats

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_seats_update_a_user_seat(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/seats");
    client.patch(&url).send().await?.json().await
}

