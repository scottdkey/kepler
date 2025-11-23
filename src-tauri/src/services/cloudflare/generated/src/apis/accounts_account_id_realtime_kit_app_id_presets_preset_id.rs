// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/presets/{preset_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_presets_preset_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/presets/{preset_id}");
    client.get(&url).send().await?.json().await
}

pub async fn delete_presets_preset_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/presets/{preset_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_presets_preset_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/presets/{preset_id}");
    client.patch(&url).send().await?.json().await
}

