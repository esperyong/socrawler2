//! HTTP client wrapper

use crate::config::Config;
use crate::error::Result;
use reqwest::{Client, Response};
use std::collections::HashMap;

/// HTTP client with custom header support
#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    custom_headers: HashMap<String, String>,
}

impl HttpClient {
    /// Create a new HTTP client with default configuration
    pub fn new(config: &Config) -> Result<Self> {
        let mut builder = Client::builder()
            .timeout(config.timeout)
            .user_agent(format!("socrawler/{}", env!("CARGO_PKG_VERSION")));

        if let Some(ref proxy) = config.https_proxy {
            builder = builder.proxy(reqwest::Proxy::https(proxy)?);
        } else if let Some(ref proxy) = config.http_proxy {
            builder = builder.proxy(reqwest::Proxy::http(proxy)?);
        }

        let client = builder.build()?;

        Ok(Self {
            client,
            custom_headers: HashMap::new(),
        })
    }

    /// Add a custom header
    pub fn add_header(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.custom_headers.insert(name.into(), value.into());
    }

    /// Parse and add headers from CLI format (e.g., "Cookie: value")
    pub fn add_headers_from_strings(&mut self, headers: &[String]) -> Result<()> {
        for header_str in headers {
            if let Some((name, value)) = header_str.split_once(':') {
                self.add_header(name.trim(), value.trim());
            }
        }
        Ok(())
    }

    /// Fetch content from a URL
    pub async fn get(&self, url: &str) -> Result<Response> {
        let mut request = self.client.get(url);

        for (name, value) in &self.custom_headers {
            request = request.header(name, value);
        }

        let response = request.send().await?;
        Ok(response)
    }

    /// Fetch text content from a URL
    pub async fn get_text(&self, url: &str) -> Result<String> {
        let response = self.get(url).await?;
        let text = response.text().await?;
        Ok(text)
    }

    /// Fetch binary content from a URL
    pub async fn get_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let response = self.get(url).await?;
        let bytes = response.bytes().await?;
        Ok(bytes.to_vec())
    }
}
