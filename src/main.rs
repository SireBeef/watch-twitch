mod config;
mod launcher;
mod tui;
mod twitch;

use color_eyre::Result;

use crate::{
    config::ConfigStore,
    launcher::{ChatLauncher, StreamLauncher},
    tui::{App, LaunchChoice},
    twitch::TwitchService,
};

fn main() -> Result<()> {
    color_eyre::install()?;
    dotenv::dotenv().ok();

    let config = match ConfigStore::load() {
        Ok(cfg) => cfg,
        Err(err) => {
            panic!("{}", err);
        }
    };

    let twitch_service =
        TwitchService::new(config.client_id, config.user_access_token, config.user_id);
    let stream_launcher = StreamLauncher::new(config.browser_auth_token);
    let chat_launcher = ChatLauncher::new();

    let streamers = twitch_service.get_live_followed()?;
    if streamers.is_empty() {
        println!("No live followed streamers.");
        return Ok(());
    }

    let terminal = ratatui::init();
    let result = App::new(streamers).run(terminal);
    ratatui::restore();

    // Launch after restoring the terminal so the TUI is fully torn down first.
    if let Some((streamer, choice)) = result? {
        let name = &streamer.login;
        match choice {
            LaunchChoice::Stream => stream_launcher.launch(name)?,
            LaunchChoice::Chat => chat_launcher.launch(name)?,
            LaunchChoice::Both => {
                stream_launcher.launch(name)?;
                chat_launcher.launch(name)?;
            }
        }
    }

    Ok(())
}
