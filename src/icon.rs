//! Icon keys stored with author links.

use nine_dev_site_lib::assets::{Asset, icons};

/// A service an author can link to.
pub struct Icon {
    pub key: &'static str,
    pub name: &'static str,
    pub asset: &'static Asset,
}

macro_rules! icons {
    ($($key:literal, $name:literal, $asset:ident;)+) => {
        &[$(Icon { key: $key, name: $name, asset: &icons::$asset }),+]
    };
}

pub static ICONS: &[Icon] = icons! {
    "anilist", "AniList", ANILIST;
    "bluesky", "Bluesky", BLUESKY;
    "discord", "Discord", DISCORD;
    "email", "Email", EMAIL;
    "facebook", "Facebook", FACEBOOK;
    "forgejo", "Forgejo", FORGEJO;
    "github", "GitHub", GITHUB;
    "gitlab", "GitLab", GITLAB;
    "instagram", "Instagram", INSTAGRAM;
    "linkedin", "LinkedIn", LINKEDIN;
    "mastodon", "Mastodon", MASTODON;
    "patreon", "Patreon", PATREON;
    "signal", "Signal", SIGNAL;
    "spotify", "Spotify", SPOTIFY;
    "threads", "Threads", THREADS;
    "twitch", "Twitch", TWITCH;
    "website", "Website", WEBSITE;
    "x", "X/Twitter", X;
    "youtube", "YouTube", YOUTUBE;
};

/// Find an icon by its stored key.
pub fn by_key(key: &str) -> Option<&'static Icon> {
    ICONS.iter().find(|icon| icon.key == key)
}
