// API module for path: /accounts/{account_id}/stream/{identifier}/downloads

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_m_p_4_downloads_list_downloads(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/downloads");
    client.get(&url).send().await?.json().await
}

pub async fn stream_m_p_4_downloads_create_downloads(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/downloads");
    client.post(&url).send().await?.json().await
}

pub async fn stream_m_p_4_downloads_delete_downloads(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/downloads");
    client.delete(&url).send().await?.json().await
}

