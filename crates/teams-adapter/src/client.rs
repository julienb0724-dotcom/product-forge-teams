use crate::auth::TeamsAuth;
use crate::config::TeamsConfig;
use crate::models::TeamsMessage;
use reqwest::Client;
use serde_json::json;
use tracing::{info, warn};

#[derive(Clone)]
pub struct TeamsClient {
    http: Client,
    auth: TeamsAuth,
    config: TeamsConfig,
}

#[derive(Debug, thiserror::Error)]
pub enum TeamsError {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("Auth error: {0}")]
    Auth(#[from] crate::auth::TeamsAuthError),
    #[error("API error ({status}): {body}")]
    Api { status: u16, body: String },
    #[error("Parse error: {0}")]
    Parse(String),
}

impl TeamsClient {
    pub fn new(config: TeamsConfig) -> Self {
        let auth = TeamsAuth::new(&config.tenant_id, &config.client_id, &config.client_secret);
        Self {
            http: Client::new(),
            auth,
            config,
        }
    }

    async fn graph_get(&self, path: &str) -> Result<serde_json::Value, TeamsError> {
        let token = self.auth.get_token().await?;
        let url = format!("{}{}", self.config.graph_api_endpoint, path);

        let resp = self.http.get(&url)
            .bearer_auth(&token)
            .send()
            .await
            .map_err(|e| TeamsError::Http(e.to_string()))?;

        let status = resp.status().as_u16();
        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(TeamsError::Api { status, body });
        }

        resp.json().await.map_err(|e| TeamsError::Parse(e.to_string()))
    }

    async fn graph_post(&self, path: &str, body: serde_json::Value) -> Result<serde_json::Value, TeamsError> {
        let token = self.auth.get_token().await?;
        let url = format!("{}{}", self.config.graph_api_endpoint, path);

        let resp = self.http.post(&url)
            .bearer_auth(&token)
            .json(&body)
            .send()
            .await
            .map_err(|e| TeamsError::Http(e.to_string()))?;

        let status = resp.status().as_u16();
        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(TeamsError::Api { status, body });
        }

        resp.json().await.map_err(|e| TeamsError::Parse(e.to_string()))
    }

    /// Post a message to a channel
    pub async fn post_message(&self, team_id: &str, channel_id: &str, text: &str, reply_to: Option<&str>) -> Result<String, TeamsError> {
        let path = match reply_to {
            Some(root_id) => format!(
                "/teams/{}/channels/{}/messages/{}/replies",
                team_id, channel_id, root_id
            ),
            None => format!(
                "/teams/{}/channels/{}/messages",
                team_id, channel_id
            ),
        };

        let body = json!({
            "body": {
                "contentType": "text",
                "content": text
            }
        });

        let resp = self.graph_post(&path, body).await?;
        let message_id = resp["id"].as_str().unwrap_or("").to_string();
        info!("Posted Teams message: {}", message_id);
        Ok(message_id)
    }

    /// Post a message with agent attribution (shows agent name)
    pub async fn post_agent_message(&self, team_id: &str, channel_id: &str, agent_name: &str, text: &str, reply_to: Option<&str>) -> Result<String, TeamsError> {
        let formatted = format!("**{}:** {}", agent_name, text);
        self.post_message(team_id, channel_id, &formatted, reply_to).await
    }

    /// Get recent messages from a channel
    pub async fn get_channel_messages(&self, team_id: &str, channel_id: &str, top: usize) -> Result<Vec<TeamsMessage>, TeamsError> {
        let path = format!(
            "/teams/{}/channels/{}/messages?$top={}",
            team_id, channel_id, top
        );

        let resp = self.graph_get(&path).await?;
        let messages: Vec<TeamsMessage> = serde_json::from_value(resp["value"].clone())
            .map_err(|e| TeamsError::Parse(e.to_string()))?;

        Ok(messages)
    }

    /// Get replies to a message (thread)
    pub async fn get_thread_replies(&self, team_id: &str, channel_id: &str, message_id: &str) -> Result<Vec<TeamsMessage>, TeamsError> {
        let path = format!(
            "/teams/{}/channels/{}/messages/{}/replies",
            team_id, channel_id, message_id
        );

        let resp = self.graph_get(&path).await?;
        let replies: Vec<TeamsMessage> = serde_json::from_value(resp["value"].clone())
            .map_err(|e| TeamsError::Parse(e.to_string()))?;

        Ok(replies)
    }

    /// Get the bot's own user ID
    pub async fn get_bot_id(&self) -> Result<String, TeamsError> {
        let resp = self.graph_get("/me").await?;
        Ok(resp["id"].as_str().unwrap_or("").to_string())
    }
}
