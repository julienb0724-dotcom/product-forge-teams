use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct TeamsConfig {
    pub tenant_id: String,
    pub client_id: String,
    pub client_secret: String,
    pub bot_id: String,
    pub team_id: Option<String>,
    pub channel_id: Option<String>,
    pub allowed_user_ids: Vec<String>,
    pub graph_api_endpoint: String,
    pub poll_interval_seconds: u64,
}

impl TeamsConfig {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            tenant_id: std::env::var("TEAMS_TENANT_ID")?,
            client_id: std::env::var("TEAMS_CLIENT_ID")?,
            client_secret: std::env::var("TEAMS_CLIENT_SECRET")?,
            bot_id: std::env::var("TEAMS_BOT_ID").unwrap_or_default(),
            team_id: std::env::var("TEAMS_TEAM_ID").ok(),
            channel_id: std::env::var("TEAMS_CHANNEL_ID").ok(),
            allowed_user_ids: std::env::var("TEAMS_ALLOWED_USER_IDS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            graph_api_endpoint: std::env::var("TEAMS_GRAPH_API_ENDPOINT")
                .unwrap_or_else(|_| "https://graph.microsoft.com/v1.0".to_string()),
            poll_interval_seconds: std::env::var("TEAMS_POLL_INTERVAL_SECONDS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
        })
    }

    pub fn is_allowed_user(&self, user_id: &str) -> bool {
        self.allowed_user_ids.is_empty() || self.allowed_user_ids.contains(&user_id.to_string())
    }
}
