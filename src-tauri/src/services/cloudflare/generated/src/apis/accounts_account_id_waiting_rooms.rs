// API module for path: /accounts/{account_id}/waiting_rooms

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_list_waiting_rooms_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/waiting_rooms");
    client.get(&url).send().await?.json().await
}

