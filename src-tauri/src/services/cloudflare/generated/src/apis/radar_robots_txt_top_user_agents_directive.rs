// API module for path: /radar/robots_txt/top/user_agents/directive

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_robots_txt_top_user_agents_by_directive(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/robots_txt/top/user_agents/directive");
    client.get(&url).send().await?.json().await
}

