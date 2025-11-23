// API module for path: /accounts/{account_id}/dex/commands/{command_id}/downloads/{filename}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_commands_command_id_downloads_filename(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/commands/{command_id}/downloads/{filename}");
    client.get(&url).send().await?.json().await
}

