// API module for path: /user/firewall/access_rules/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_access_rules_for_a_user_list_ip_access_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/firewall/access_rules/rules");
    client.get(&url).send().await?.json().await
}

pub async fn ip_access_rules_for_a_user_create_an_ip_access_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/firewall/access_rules/rules");
    client.post(&url).send().await?.json().await
}

