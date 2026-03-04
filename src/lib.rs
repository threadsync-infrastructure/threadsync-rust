use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use serde::{Deserialize, Serialize};

pub mod error;
pub use error::Error;

const DEFAULT_BASE_URL: &str = "https://api.threadsync.io/v1";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub provider: String,
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source: Endpoint,
    pub destination: Endpoint,
    pub schedule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Endpoint {
    pub connection: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub id: String,
    pub status: String,
    pub records_synced: Option<i64>,
}

pub struct Client {
    http: reqwest::Client,
    base_url: String,
}

impl Client {
    pub fn new(token: &str) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token)).unwrap(),
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(&format!("threadsync-rust/{}", VERSION)).unwrap(),
        );

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        Self {
            http,
            base_url: DEFAULT_BASE_URL.to_string(),
        }
    }

    pub fn connections(&self) -> ConnectionsAPI {
        ConnectionsAPI { client: self }
    }

    pub fn sync(&self) -> SyncAPI {
        SyncAPI { client: self }
    }

    async fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&impl Serialize>,
    ) -> Result<T, Error> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.http.request(method, &url);
        if let Some(b) = body {
            req = req.json(b);
        }
        let resp = req.send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let text = resp.text().await.unwrap_or_default();
            return Err(Error::Api { status, message: text });
        }
        Ok(resp.json().await?)
    }
}

pub struct ConnectionsAPI<'a> {
    client: &'a Client,
}

impl<'a> ConnectionsAPI<'a> {
    pub async fn create(&self, provider: &str) -> Result<Connection, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                "/connections",
                Some(&serde_json::json!({ "provider": provider })),
            )
            .await
    }

    pub async fn get(&self, id: &str) -> Result<Connection, Error> {
        self.client
            .request::<Connection>(
                reqwest::Method::GET,
                &format!("/connections/{}", id),
                None::<&()>,
            )
            .await
    }
}

pub struct SyncAPI<'a> {
    client: &'a Client,
}

impl<'a> SyncAPI<'a> {
    pub async fn create(&self, config: SyncConfig) -> Result<SyncResult, Error> {
        self.client
            .request(reqwest::Method::POST, "/syncs", Some(&config))
            .await
    }

    pub async fn get(&self, id: &str) -> Result<SyncResult, Error> {
        self.client
            .request::<SyncResult>(
                reqwest::Method::GET,
                &format!("/syncs/{}", id),
                None::<&()>,
            )
            .await
    }
}
