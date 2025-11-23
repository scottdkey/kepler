// API module for path: /accounts/{account_id}/firewall/access_rules/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_access_rules_for_an_account_get_an_ip_access_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/firewall/access_rules/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn ip_access_rules_for_an_account_delete_an_ip_access_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/firewall/access_rules/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn ip_access_rules_for_an_account_update_an_ip_access_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/firewall/access_rules/rules/{rule_id}");
    client.patch(&url).send().await?.json().await
}

