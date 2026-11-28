use serde::Deserialize;

const FOLLOWED_STREAMS_URL: &str = "https://api.twitch.tv/helix/streams/followed";

pub struct Streamer {
    /// Lowercase login name, used in URLs and for chatterino.
    pub login: String,
    /// Display name, shown in the UI.
    pub name: String,
    pub game: String,
}

#[derive(Deserialize)]
struct FollowedStreamsResponse {
    data: Vec<StreamData>,
    pagination: Pagination,
}

#[derive(Deserialize)]
struct StreamData {
    user_login: String,
    user_name: String,
    game_name: String,
}

#[derive(Deserialize)]
struct Pagination {
    cursor: Option<String>,
}

pub struct TwitchService {
    client: reqwest::blocking::Client,
    client_id: String,
    user_access_token: String,
    user_id: String,
}

impl TwitchService {
    pub fn new(client_id: String, user_access_token: String, user_id: String) -> Self {
        Self {
            client: reqwest::blocking::Client::new(),
            client_id,
            user_access_token,
            user_id,
        }
    }

    pub fn get_live_followed(&self) -> reqwest::Result<Vec<Streamer>> {
        let mut streamers = Vec::new();
        let mut cursor: Option<String> = None;

        loop {
            let mut query = vec![("user_id", self.user_id.as_str()), ("first", "100")];
            if let Some(after) = &cursor {
                query.push(("after", after));
            }

            let resp: FollowedStreamsResponse = self
                .client
                .get(FOLLOWED_STREAMS_URL)
                .header("Client-Id", &self.client_id)
                .bearer_auth(&self.user_access_token)
                .query(&query)
                .send()?
                .error_for_status()?
                .json()?;

            streamers.extend(resp.data.into_iter().map(|s| Streamer {
                login: s.user_login,
                name: s.user_name,
                game: s.game_name,
            }));

            match resp.pagination.cursor {
                Some(next) if !next.is_empty() => cursor = Some(next),
                _ => break,
            }
        }

        Ok(streamers)
    }
}
