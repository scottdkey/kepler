use anyhow::Result;
use reqwest::Client;
use serde_json::json;
use std::time::Duration;
use url::Url;

pub struct UnraidGraphQLClient {
    base_url: Url,
    client: Client,
    auth_token: Option<String>,
}

impl UnraidGraphQLClient {
    pub fn new(base_url: &str, auth_token: Option<String>) -> Result<Self> {
        let mut url = Url::parse(base_url)?;
        // If URL is HTTP, try HTTPS instead (server redirects HTTP to HTTPS)
        if url.scheme() == "http" && !url.host_str().unwrap_or("").starts_with("localhost") {
            url.set_scheme("https").ok();
        }
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .danger_accept_invalid_certs(true) // Unraid may use self-signed certs
            .redirect(reqwest::redirect::Policy::limited(5)) // Follow redirects
            .build()?;
        
        Ok(Self {
            base_url: url,
            client,
            auth_token,
        })
    }

    pub fn from_server_url(server_url: &str, auth_token: Option<String>) -> Result<Self> {
        // GraphQL endpoint is at /graphql
        // Use HTTPS by default (server redirects HTTP to HTTPS)
        let graphql_url = if server_url.starts_with("http") {
            let base = server_url.trim_end_matches('/');
            // Check if /graphql is already in the URL
            let url = if base.ends_with("/graphql") {
                base.to_string()
            } else {
                format!("{}/graphql", base)
            };
            // Convert HTTP to HTTPS (except localhost)
            if url.starts_with("http://") && !url.contains("localhost") {
                url.replace("http://", "https://")
            } else {
                url
            }
        } else {
            // If it's just an IP/hostname, use HTTPS
            if server_url.ends_with("/graphql") {
                format!("https://{}", server_url)
            } else {
                format!("https://{}/graphql", server_url)
            }
        };
        
        Self::new(&graphql_url, auth_token)
    }

    pub async fn query<T: serde::de::DeserializeOwned>(
        &self,
        query: &str,
        variables: Option<serde_json::Value>,
    ) -> Result<T> {
        // Ensure query is not empty
        let query = query.trim();
        if query.is_empty() {
            anyhow::bail!("GraphQL query cannot be empty");
        }
        
        // Extract operation name from query if present (for x-apollo-operation-name header)
        let operation_name = query
            .lines()
            .find_map(|line| {
                let line = line.trim();
                if line.starts_with("query ") || line.starts_with("mutation ") {
                    line.split_whitespace()
                        .nth(1)
                        .map(|s| s.trim_end_matches('{').trim().to_string())
                } else {
                    None
                }
            });
        
        // Build the request body as a JSON object
        let body = json!({
            "query": query,
            "variables": variables.unwrap_or(json!({}))
        });
        
        let mut request = self.client
            .post(self.base_url.as_str())
            .header("apollo-require-preflight", "true");
        
        // Add operation name header if we found one
        if let Some(op_name) = &operation_name {
            request = request.header("x-apollo-operation-name", op_name);
        }
        
        // Add authentication if available
        if let Some(token) = &self.auth_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }
        
        // Use .json() which properly handles Content-Type and serialization
        let response = request.json(&body).send().await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("GraphQL request failed ({}): {}", status, error_text);
        }
        
        let result: T = response.json().await?;
        Ok(result)
    }

    /// Get the GraphQL schema via introspection
    pub async fn introspect(&self) -> Result<serde_json::Value> {
        // Standard GraphQL introspection query
        let introspection_query = r#"
            query IntrospectionQuery {
                __schema {
                    queryType {
                        name
                        fields(includeDeprecated: true) {
                            name
                            description
                            args {
                                ...InputValue
                            }
                            type {
                                ...TypeRef
                            }
                            isDeprecated
                            deprecationReason
                        }
                    }
                    mutationType {
                        name
                        fields(includeDeprecated: true) {
                            name
                            description
                            args {
                                ...InputValue
                            }
                            type {
                                ...TypeRef
                            }
                            isDeprecated
                            deprecationReason
                        }
                    }
                    types {
                        ...FullType
                    }
                }
            }
            fragment FullType on __Type {
                kind
                name
                description
                fields(includeDeprecated: true) {
                    name
                    description
                    args {
                        ...InputValue
                    }
                    type {
                        ...TypeRef
                    }
                    isDeprecated
                    deprecationReason
                }
                inputFields {
                    ...InputValue
                }
                interfaces {
                    ...TypeRef
                }
                enumValues(includeDeprecated: true) {
                    name
                    description
                    isDeprecated
                    deprecationReason
                }
                possibleTypes {
                    ...TypeRef
                }
            }
            fragment InputValue on __InputValue {
                name
                description
                type { ...TypeRef }
                defaultValue
            }
            fragment TypeRef on __Type {
                kind
                name
                ofType {
                    kind
                    name
                    ofType {
                        kind
                        name
                        ofType {
                            kind
                            name
                            ofType {
                                kind
                                name
                                ofType {
                                    kind
                                    name
                                    ofType {
                                        kind
                                        name
                                        ofType {
                                            kind
                                            name
                                            ofType {
                                                kind
                                                name
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        "#;
        
        self.query::<serde_json::Value>(introspection_query, None).await
    }

}

