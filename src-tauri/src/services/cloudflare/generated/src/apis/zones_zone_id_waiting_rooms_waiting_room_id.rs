// API module for path: /zones/{zone_id}/waiting_rooms/{waiting_room_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_waiting_room_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}");
    client.get(&url).send().await?.json().await
}

pub async fn waiting_room_update_waiting_room(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}");
    client.put(&url).send().await?.json().await
}

pub async fn waiting_room_delete_waiting_room(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn waiting_room_patch_waiting_room(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}");
    client.patch(&url).send().await?.json().await
}

