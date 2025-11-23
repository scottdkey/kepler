// API module for path: /accounts/{account_id}/cloudforce-one/events/tags/categories/{category_uuid}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn delete_TagCategoryDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/tags/categories/{category_uuid}");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_TagCategoryUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/tags/categories/{category_uuid}");
    client.patch(&url).send().await?.json().await
}

