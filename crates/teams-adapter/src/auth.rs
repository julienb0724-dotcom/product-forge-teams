use reqwest::Client;
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc, Duration};
use tracing::{info, error};

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: i64,
}

#[derive(Clone)]
pub struct TeamsAuth {
    client: Client,
    tenant_id: String,
    client_id: String,
    client_secret: String,
    token: Arc<RwLock<Option<CachedToken>>>,
}

#[derive(Debug, Clone)]
struct CachedToken {
    access_token: String,
    expires_at: DateTime<Utc>,
}

impl TeamsAuth {
    pub fn new(tenant_id: &str, client_id: &str, client_secret: &str) -> Self {
        Self {
            client: Client::new(),
            tenant_id: tenant_id.to_string(),
            client_id: client_id.to_string(),
            client_secret: client_secret.to_string(),
            token: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn get_token(&self) -> Result<String, TeamsAuthError> {
        // Check cached token
        {
            let cached = self.token.read().await;
            if let Some(ref t) = *cached {
                if t.expires_at > Utc::now() + Duration::minutes(5) {
                    return Ok(t.access_token.clone());
                }
            }
        }

        // Fetch new token
        let url = format!(
            "https://login.microsoftonline.com/{}/oauth2/v2.0/token",
            self.tenant_id
        );

        let resp = self.client
            .post(&url)
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.client_secret.as_str()),
                ("scope", "https://graph.microsoft.com/.default"),
                ("grant_type", "client_credentials"),
            ])
            .send()
            .await
            .map_err(|e| TeamsAuthError::RequestFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            error!("Token request failed: {}", body);
            return Err(TeamsAuthError::TokenFailed(body));
        }

        let token_resp: TokenResponse = resp.json().await
            .map_err(|e| TeamsAuthError::ParseFailed(e.to_string()))?;

        let cached = CachedToken {
            access_token: token_resp.access_token.clone(),
            expires_at: Utc::now() + Duration::seconds(token_resp.expires_in),
        };

        info!("Teams auth token refreshed, expires in {}s", token_resp.expires_in);
        *self.token.write().await = Some(cached);

        Ok(token_resp.access_token)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TeamsAuthError {
    #[error("Token request failed: {0}")]
    RequestFailed(String),
    #[error("Token response failed: {0}")]
    TokenFailed(String),
    #[error("Token parse failed: {0}")]
    ParseFailed(String),
}
