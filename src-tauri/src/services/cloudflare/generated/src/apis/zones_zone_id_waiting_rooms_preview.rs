// API module for path: /zones/{zone_id}/waiting_rooms/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_create_a_custom_waiting_room_page_preview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/preview");
    client.post(&url).send().await?.json().await
}

