// API module for path: /zones/{zone_id}/waiting_rooms/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_get_zone_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/settings");
    client.get(&url).send().await?.json().await
}

pub async fn waiting_room_update_zone_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/settings");
    client.put(&url).send().await?.json().await
}

pub async fn waiting_room_patch_zone_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/settings");
    client.patch(&url).send().await?.json().await
}

