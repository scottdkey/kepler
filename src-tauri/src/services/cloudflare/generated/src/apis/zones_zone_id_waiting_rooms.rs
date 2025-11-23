// API module for path: /zones/{zone_id}/waiting_rooms

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_list_waiting_rooms(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms");
    client.get(&url).send().await?.json().await
}

pub async fn waiting_room_create_waiting_room(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms");
    client.post(&url).send().await?.json().await
}

