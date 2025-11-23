// API module for path: /radar/email/security/timeseries_groups/threat_category

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_email_security_timeseries_group_by_threat_category(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/email/security/timeseries_groups/threat_category");
    client.get(&url).send().await?.json().await
}

