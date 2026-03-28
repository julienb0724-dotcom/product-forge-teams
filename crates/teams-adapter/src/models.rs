use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsMessage {
    pub id: String,
    pub body: TeamsMessageBody,
    pub from: Option<TeamsIdentity>,
    #[serde(rename = "chatId")]
    pub chat_id: Option<String>,
    #[serde(rename = "channelIdentity")]
    pub channel_identity: Option<TeamsChannelIdentity>,
    #[serde(rename = "replyToId")]
    pub reply_to_id: Option<String>,
    #[serde(rename = "createdDateTime")]
    pub created_date_time: Option<DateTime<Utc>>,
    pub mentions: Option<Vec<TeamsMention>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsMessageBody {
    pub content: String,
    #[serde(rename = "contentType")]
    pub content_type: String, // "text" or "html"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsIdentity {
    pub user: Option<TeamsUser>,
    pub application: Option<TeamsApplication>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsUser {
    pub id: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsApplication {
    pub id: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsChannelIdentity {
    #[serde(rename = "teamId")]
    pub team_id: String,
    #[serde(rename = "channelId")]
    pub channel_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsMention {
    pub id: i32,
    #[serde(rename = "mentionText")]
    pub mention_text: String,
    pub mentioned: TeamsMentioned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamsMentioned {
    pub user: Option<TeamsUser>,
    pub application: Option<TeamsApplication>,
}

/// Platform-agnostic event (matches Pennyworth's SlackEvent shape)
#[derive(Debug, Clone)]
pub struct PlatformEvent {
    pub event_type: String,      // "message", "reaction"
    pub user_id: Option<String>,
    pub text: Option<String>,
    pub channel_id: String,
    pub message_id: String,
    pub thread_id: String,       // "channel_id:root_message_id"
    pub is_thread_reply: bool,
    pub is_bot: bool,
}

impl TeamsMessage {
    /// Convert Teams message to platform-agnostic event
    pub fn to_platform_event(&self, _bot_id: &str) -> PlatformEvent {
        let user_id = self.from.as_ref()
            .and_then(|f| f.user.as_ref())
            .map(|u| u.id.clone());

        let is_bot = self.from.as_ref()
            .and_then(|f| f.application.as_ref())
            .is_some();

        let channel_id = self.channel_identity.as_ref()
            .map(|c| c.channel_id.clone())
            .or_else(|| self.chat_id.clone())
            .unwrap_or_default();

        let is_reply = self.reply_to_id.is_some();
        let root_id = self.reply_to_id.clone().unwrap_or_else(|| self.id.clone());
        let thread_id = format!("{}:{}", channel_id, root_id);

        // Strip HTML tags and mentions from content
        let text = strip_html(&self.body.content);

        PlatformEvent {
            event_type: "message".to_string(),
            user_id,
            text: Some(text),
            channel_id,
            message_id: self.id.clone(),
            thread_id,
            is_thread_reply: is_reply,
            is_bot,
        }
    }
}

fn strip_html(html: &str) -> String {
    // Simple HTML tag removal for Teams messages
    let mut result = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(ch),
            _ => {}
        }
    }
    result.trim().to_string()
}
