// API module for path: /zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}/details

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_preview_active_event_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}/details");
    client.get(&url).send().await?.json().await
}

