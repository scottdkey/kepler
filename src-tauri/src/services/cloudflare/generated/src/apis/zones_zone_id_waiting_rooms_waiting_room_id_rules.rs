// API module for path: /zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waiting_room_list_waiting_room_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules");
    client.get(&url).send().await?.json().await
}

pub async fn waiting_room_create_waiting_room_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules");
    client.post(&url).send().await?.json().await
}

pub async fn waiting_room_replace_waiting_room_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules");
    client.put(&url).send().await?.json().await
}

