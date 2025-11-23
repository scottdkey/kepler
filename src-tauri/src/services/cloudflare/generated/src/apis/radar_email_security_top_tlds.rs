// API module for path: /radar/email/security/top/tlds

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_email_security_top_tlds_by_messages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/email/security/top/tlds");
    client.get(&url).send().await?.json().await
}

