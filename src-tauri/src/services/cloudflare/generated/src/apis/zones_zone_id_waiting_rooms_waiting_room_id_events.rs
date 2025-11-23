// API module for path: /zones/{zone_id}/waiting_rooms/{waiting_room_id}/events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_list_events(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events");
    client.get(&url).send().await?.json().await
}

pub async fn waiting_room_create_event(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events");
    client.post(&url).send().await?.json().await
}

