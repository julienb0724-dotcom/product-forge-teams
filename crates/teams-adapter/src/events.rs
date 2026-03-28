use crate::client::TeamsClient;
use crate::config::TeamsConfig;
use crate::models::PlatformEvent;
use std::collections::HashSet;
use tokio::time::{sleep, Duration};
use tracing::{info, warn, debug, error};

/// Polls Teams for new messages and converts to platform events.
///
/// Teams doesn't have a Socket Mode equivalent — we poll the Graph API.
/// For production, this should be replaced with a Teams webhook subscription
/// (requires a public HTTPS endpoint).
pub struct TeamsEventListener {
    client: TeamsClient,
    config: TeamsConfig,
    seen_messages: HashSet<String>,
}

impl TeamsEventListener {
    pub fn new(client: TeamsClient, config: TeamsConfig) -> Self {
        Self {
            client,
            config,
            seen_messages: HashSet::new(),
        }
    }

    /// Run the event loop forever, calling handler for each new message.
    pub async fn run<F, Fut>(&mut self, handler: F)
    where
        F: Fn(PlatformEvent) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        let team_id = self.config.team_id.as_deref().unwrap_or("");
        let channel_id = self.config.channel_id.as_deref().unwrap_or("");

        if team_id.is_empty() || channel_id.is_empty() {
            error!("TEAMS_TEAM_ID and TEAMS_CHANNEL_ID must be set");
            return;
        }

        info!("Teams event listener started (polling every {}s)", self.config.poll_interval_seconds);

        loop {
            match self.poll_once(team_id, channel_id, &handler).await {
                Ok(count) => {
                    if count > 0 {
                        debug!("Processed {} new messages", count);
                    }
                }
                Err(e) => {
                    warn!("Poll error: {}. Retrying in {}s", e, self.config.poll_interval_seconds * 2);
                    sleep(Duration::from_secs(self.config.poll_interval_seconds * 2)).await;
                    continue;
                }
            }

            sleep(Duration::from_secs(self.config.poll_interval_seconds)).await;
        }
    }

    async fn poll_once<F, Fut>(&mut self, team_id: &str, channel_id: &str, handler: &F) -> Result<usize, crate::client::TeamsError>
    where
        F: Fn(PlatformEvent) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        let messages = self.client.get_channel_messages(team_id, channel_id, 10).await?;
        let mut count = 0;

        for msg in &messages {
            if self.seen_messages.contains(&msg.id) {
                continue;
            }
            self.seen_messages.insert(msg.id.clone());

            let event = msg.to_platform_event(&self.config.bot_id);

            // Skip bot messages
            if event.is_bot {
                continue;
            }

            // Check allowlist
            if let Some(ref user_id) = event.user_id {
                if !self.config.is_allowed_user(user_id) {
                    debug!("Ignoring message from non-allowed user: {}", user_id);
                    continue;
                }
            }

            handler(event).await;
            count += 1;

            // Also check thread replies
            let replies = self.client.get_thread_replies(team_id, channel_id, &msg.id).await.unwrap_or_default();
            for reply in &replies {
                if self.seen_messages.contains(&reply.id) {
                    continue;
                }
                self.seen_messages.insert(reply.id.clone());

                let reply_event = reply.to_platform_event(&self.config.bot_id);
                if reply_event.is_bot {
                    continue;
                }
                if let Some(ref user_id) = reply_event.user_id {
                    if !self.config.is_allowed_user(user_id) {
                        continue;
                    }
                }

                handler(reply_event).await;
                count += 1;
            }
        }

        // Prevent unbounded growth
        if self.seen_messages.len() > 10000 {
            self.seen_messages.clear();
        }

        Ok(count)
    }
}
