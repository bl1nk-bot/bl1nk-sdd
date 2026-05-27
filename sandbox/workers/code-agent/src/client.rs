//! # Kilo Gateway Client
//!
//! Client for Kilo Gateway code generation API.

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Kilo Gateway client
pub struct KiloClient {
    base_url: String,
    client: reqwest::Client,
}

impl KiloClient {
    /// Create a new Kilo Gateway client
    pub fn new() -> Self {
        Self {
            base_url: std::env::var("KILO_GATEWAY_URL")
                .unwrap_or_else(|_| "http://localhost:8081".to_string()),
            client: reqwest::Client::new(),
        }
    }

    /// Generate code using Kilo Gateway
    pub async fn generate_code(
        &self,
        task: &str,
        language: &str,
        context: Option<&str>,
    ) -> Result<String> {
        let request = serde_json::json!({
            "task": task,
            "language": language,
            "context": context,
        });

        let response = self.client
            .post(format!("{}/generate", self.base_url))
            .json(&request)
            .send()
            .await?;

        let result: KiloResponse = response.json().await?;

        Ok(result.code)
    }
}

/// Kilo Gateway response
#[derive(Debug, Deserialize)]
pub struct KiloResponse {
    pub code: String,
    pub quality_score: Option<f32>,
}

impl Default for KiloClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = KiloClient::new();
        assert!(!client.base_url.is_empty());
    }
}