pub struct ConfigStore {
    pub user_id: String,
    pub user_access_token: String,
    pub browser_auth_token: Option<String>,
    pub client_id: String,
}

impl ConfigStore {
    pub fn load() -> Result<ConfigStore, &'static str> {
        let Ok(user_id) = std::env::var("USER_ID") else {
            return Err("Missing Env Var USER_ID");
        };

        let Ok(user_access_token) = std::env::var("USER_ACCESS_TOKEN") else {
            return Err("Missing Env Var USER_ACCESS_TOKEN");
        };

        // Optional: only needed to skip ads with a Turbo/subscribed account.
        let browser_auth_token = std::env::var("BROWSER_AUTH_TOKEN")
            .ok()
            .filter(|t| !t.is_empty());

        let Ok(client_id) = std::env::var("CLIENT_ID") else {
            return Err("Missing Env Var CLIENT_ID");
        };

        Ok(ConfigStore {
            user_id: user_id,
            user_access_token: user_access_token,
            browser_auth_token: browser_auth_token,
            client_id: client_id,
        })
    }
}
