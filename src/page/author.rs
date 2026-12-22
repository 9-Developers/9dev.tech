//! Author profile page.

use askama::Template;
use axum::extract::State;
use nine_dev_site_lib::assets::{Asset, icons};
use tracing::warn;

use super::{PageError, PageResult, Slug, render, render_markdown};
use crate::{
    AppState,
    database::{AuthorLink, get_author, list_author_links},
    icon,
    static_assets::{self, PROFILE_PICTURES},
};

#[derive(Template)]
#[template(path = "author.html")]
struct AuthorPage {
    section: &'static str,
    title: String,
    picture: Option<&'static str>,
    about: String,
    links: Vec<LinkView>,
}

struct LinkView {
    icon: &'static Asset,
    label: String,
    url: Option<String>,
}

impl From<AuthorLink> for LinkView {
    fn from(link: AuthorLink) -> Self {
        let icon = icon::by_key(&link.icon);
        if icon.is_none() {
            warn!(icon = link.icon, "unknown author link icon");
        }
        let service = icon.map_or("Website", |icon| icon.name);
        Self {
            icon: icon.map_or(&icons::WEBSITE, |icon| icon.asset),
            label: link
                .label
                .map_or_else(|| service.to_owned(), |label| format!("{service}: {label}")),
            url: link.url,
        }
    }
}

/// An author's profile and links.
///
/// # Errors
/// Returns a 404 page for unknown authors, or a 500 page if loading or rendering fails.
pub async fn author(State(state): State<AppState>, Slug(slug): Slug) -> PageResult {
    let author = get_author(&state.db_pool, &slug)
        .await?
        .ok_or(PageError::NotFound)?;
    let links = list_author_links(&state.db_pool, author.id).await?;
    render(&AuthorPage {
        section: "",
        title: author.name,
        picture: author
            .picture
            .and_then(|file| static_assets::find_url(&format!("{PROFILE_PICTURES}/{file}"))),
        about: render_markdown(&author.about),
        links: links.into_iter().map(Into::into).collect(),
    })
}
