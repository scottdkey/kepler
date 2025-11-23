// API module for path: /zones/{zone_id}/waiting_rooms/{waiting_room_id}/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_get_waiting_room_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/status");
    client.get(&url).send().await?.json().await
}

