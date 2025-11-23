// API module for path: /radar/http/top/ases/ip_version/{ip_version}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_http_top_ases_by_ip_version(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/http/top/ases/ip_version/{ip_version}");
    client.get(&url).send().await?.json().await
}

