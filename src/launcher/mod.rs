use std::io;
use std::process::{Command, Stdio};

pub struct StreamLauncher {
    browser_auth_token: Option<String>,
}

impl StreamLauncher {
    pub fn new(browser_auth_token: Option<String>) -> Self {
        Self { browser_auth_token }
    }

    pub fn launch(&self, name: &str) -> io::Result<()> {
        let mut cmd = Command::new("streamlink");
        cmd.arg("--twitch-low-latency");

        match &self.browser_auth_token {
            Some(token) => cmd.arg(format!("--twitch-api-header=Authorization=OAuth {token}")),
            None => cmd.arg("--twitch-disable-ads"),
        };

        cmd.args([
            "-p",
            "mpv",
            "--player-args",
            "--gpu-context=wayland --ontop",
        ])
        .arg(format!("https://twitch.tv/{name}"))
        .arg("best")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
        Ok(())
    }
}

pub struct ChatLauncher;

impl ChatLauncher {
    pub fn new() -> Self {
        Self
    }

    pub fn launch(&self, name: &str) -> io::Result<()> {
        Command::new("chatterino")
            .args(["-c", name])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }
}
