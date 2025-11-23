// API module for path: /accounts/{account_id}/cloudforce-one/events/tags/{tag_uuid}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn delete_TagDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/tags/{tag_uuid}");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_TagUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/tags/{tag_uuid}");
    client.patch(&url).send().await?.json().await
}

