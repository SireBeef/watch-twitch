### Watch Twitch

## Overview

Small cli program to view your followed streamers who are currently live.
Prompts user for if they want to open just the stream, chat, or both.
Uses streamlink, mpv, and chatterino so you can enjoy twitch.  No need for the browser.

Written in Rust with [Ratatui](https://ratatui.rs).

## Requirements

Download and install the following tools:
* streamlink
* mpv
* chatterino

## Building

```sh
cargo build --release
```

The binary ends up at `target/release/watch-twitch`.

## Usage

* `↑`/`k` and `↓`/`j` to move, `g`/`G` to jump to the top/bottom
* `/` to filter the list, `enter` to keep the filter, `esc` to clear it
* `enter` to pick a streamer, then `1` stream, `2` chat, or `3` both
* `q` or `ctrl+c` to quit

## Env Vars

Set these in your environment or in a `.env` file in the directory you run it from.

https://streamlink.github.io/cli/plugins/twitch.html#authentication

USER_ID -- Account ID of streamer
USER_ACCESS_TOKEN -- OAUTH token w/ user:read:follows permissions used for getting followers
BROWSER_AUTH_TOKEN -- (optional) Used for watching authenticated video feed.  Used to skip adds if subbed to the stream you are watching or if you have turbo. See above link on how to acquire this token.
CLIENT_ID -- client ID of twitch dev app

## Notes

Occasionally the USER_ACCESS_TOKEN will expire.  To get a new one navigate to:

https://id.twitch.tv/oauth2/authorize?client_id=8atkdavwtqfm166hvwssc448vfaen2&redirect_uri=https://localhost:8080&response_type=token&scope=user:read:follows
then copy the token from the URL after the redirect takes place.

## License

This project is licensed under the MIT license ([LICENSE](./LICENSE))
