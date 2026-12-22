//! The signed-in admin's own author profile.

use askama::Template;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::Form;
use serde::Deserialize;

use super::{AdminView, STALE_FORM, render_with_status, signed_in};
use crate::{
    AdminSession, AppState, csrf,
    database::{AuthorLink, get_author_by_id, list_author_links, update_author},
    icon::{self, ICONS, Icon},
    page::{
        PageError, SavedQuery, render_markdown,
        validation::{NAME_MAX, TITLE_MAX, markdown_error, required_error, text_error},
    },
    static_assets::profile_pictures,
};

const URL_MAX: usize = 2048;
const MAX_LINKS: usize = 50;
const BLANK_LINKS: usize = 3;

/// Links are sent as four parallel lists, with one entry in each for every row.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct ProfileForm {
    name: String,
    about: String,
    picture: String,
    link_order: Vec<String>,
    link_icon: Vec<String>,
    link_url: Vec<String>,
    link_label: Vec<String>,
    csrf_token: String,
}

/// A row in the links table. Rows without an icon are blank.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct LinkRow {
    order: String,
    icon: String,
    url: String,
    label: String,
}

#[derive(Template)]
#[template(path = "admin/profile.html")]
struct ProfilePage {
    section: &'static str,
    title: &'static str,
    admin: AdminView,
    slug: String,
    name: String,
    about: String,
    about_html: String,
    picture: String,
    pictures: Vec<&'static str>,
    icons: &'static [Icon],
    links: Vec<LinkRow>,
    errors: Vec<String>,
    saved: bool,
}

/// Profile editor.
///
/// # Errors
/// Returns a 500 page if loading or rendering fails.
pub async fn edit_profile(
    State(state): State<AppState>,
    session: AdminSession,
    Query(query): Query<SavedQuery>,
) -> Result<Response, PageError> {
    let author_id = signed_in(&session)?.author_id;
    let author = get_author_by_id(&state.db_pool, author_id)
        .await?
        .ok_or(PageError::NotFound)?;
    let links = list_author_links(&state.db_pool, author_id).await?;
    let form = ProfileForm {
        name: author.name,
        about: author.about,
        picture: author.picture.unwrap_or_default(),
        ..ProfileForm::default()
    };
    let rows = (1..)
        .zip(links)
        .map(|(order, link): (usize, AuthorLink)| LinkRow {
            order: order.to_string(),
            // Unknown services already show the website icon. An unselected row would be removed.
            icon: icon::by_key(&link.icon)
                .map_or("website", |icon| icon.key)
                .to_owned(),
            url: link.url.unwrap_or_default(),
            label: link.label.unwrap_or_default(),
        })
        .collect();
    let saved = query.saved.is_some();
    render_profile(
        &session,
        StatusCode::OK,
        author.slug,
        form,
        rows,
        Vec::new(),
        saved,
    )
    .await
}

/// Save the signed-in admin's profile. Other profiles cannot be chosen.
///
/// # Errors
/// Returns a 500 page if loading, saving or rendering fails. Invalid forms are shown again.
pub async fn save_profile(
    State(state): State<AppState>,
    session: AdminSession,
    Form(form): Form<ProfileForm>,
) -> Result<Response, PageError> {
    let author_id = signed_in(&session)?.author_id;
    let author = get_author_by_id(&state.db_pool, author_id)
        .await?
        .ok_or(PageError::NotFound)?;
    let rows = link_rows(&form);
    if !csrf::verify(&session.session, &form.csrf_token).await? {
        let errors = vec![STALE_FORM.to_owned()];
        return render_profile(
            &session,
            StatusCode::FORBIDDEN,
            author.slug,
            form,
            rows,
            errors,
            false,
        )
        .await;
    }

    let mut errors: Vec<String> = [
        required_error(&form.name, "Name", NAME_MAX),
        markdown_error(&form.about, "About"),
        // Keep a stored picture that is no longer available, but do not accept new ones.
        (!form.picture.is_empty()
            && author.picture.as_deref() != Some(&form.picture)
            && !profile_pictures().any(|picture| picture == form.picture))
        .then(|| "Choose a picture from the list.".to_owned()),
    ]
    .into_iter()
    .flatten()
    .collect();
    let links = validate_links(&rows, &mut errors);
    if !errors.is_empty() {
        return render_profile(
            &session,
            StatusCode::UNPROCESSABLE_ENTITY,
            author.slug,
            form,
            rows,
            errors,
            false,
        )
        .await;
    }

    update_author(
        &state.db_pool,
        author_id,
        form.name.trim(),
        form.about.trim(),
        Some(form.picture.as_str()).filter(|picture| !picture.is_empty()),
        &links,
    )
    .await?;
    Ok(Redirect::to("/admin/profile?saved").into_response())
}

/// Combine the parallel lists, dropping blank rows and sorting by the order field.
fn link_rows(form: &ProfileForm) -> Vec<LinkRow> {
    let mut rows: Vec<_> = form
        .link_icon
        .iter()
        .zip(&form.link_url)
        .zip(&form.link_label)
        .zip(&form.link_order)
        .map(|(((icon, url), label), order)| LinkRow {
            order: order.trim().to_owned(),
            icon: icon.clone(),
            url: url.trim().to_owned(),
            label: label.trim().to_owned(),
        })
        .filter(|row| !(row.icon.is_empty() && row.url.is_empty() && row.label.is_empty()))
        .collect();
    // Rows without a usable number go last, in the order they were sent.
    rows.sort_by_key(|row| row.order.parse::<u32>().unwrap_or(u32::MAX));
    rows
}

/// Check every row. Rows with their icon cleared are removed.
fn validate_links(rows: &[LinkRow], errors: &mut Vec<String>) -> Vec<AuthorLink> {
    if rows.iter().filter(|row| !row.icon.is_empty()).count() > MAX_LINKS {
        errors.push(format!("Add at most {MAX_LINKS} links."));
        return Vec::new();
    }
    let mut links = Vec::new();
    for (number, row) in (1..).zip(rows) {
        let error = if row.icon.is_empty() {
            continue;
        } else if icon::by_key(&row.icon).is_none() {
            Some("Choose a service from the list.".to_owned())
        } else if row.url.is_empty() && row.label.is_empty() {
            Some("Enter a URL or a label.".to_owned())
        } else if !row.url.is_empty() && !is_link_url(&row.url) {
            Some("The URL must start with https://, http:// or mailto:.".to_owned())
        } else {
            text_error(&row.url, "The URL", URL_MAX)
                .or_else(|| text_error(&row.label, "The label", TITLE_MAX))
        };
        if let Some(error) = error {
            errors.push(format!("Link {number}: {error}"));
        }
        let optional = |text: &str| Some(text.to_owned()).filter(|text| !text.is_empty());
        links.push(AuthorLink {
            icon: row.icon.clone(),
            url: optional(&row.url),
            label: optional(&row.label),
        });
    }
    links
}

/// Matches the database's check, and also rejects spaces and control characters.
fn is_link_url(url: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| url.len() > scheme.len() && url.starts_with(scheme))
        && !url.contains(|character: char| character.is_whitespace() || character.is_control())
}

async fn render_profile(
    session: &AdminSession,
    status: StatusCode,
    slug: String,
    form: ProfileForm,
    mut links: Vec<LinkRow>,
    errors: Vec<String>,
    saved: bool,
) -> Result<Response, PageError> {
    for (number, row) in (1..).zip(&mut links) {
        row.order = i32::to_string(&number);
    }
    links.extend(std::iter::repeat_n(LinkRow::default(), BLANK_LINKS));
    let page = ProfilePage {
        section: "",
        title: "Profile",
        admin: AdminView::new(session).await?,
        slug,
        about_html: if markdown_error(&form.about, "About").is_none() {
            render_markdown(&form.about)
        } else {
            String::new()
        },
        name: form.name,
        about: form.about,
        picture: form.picture,
        pictures: profile_pictures().collect(),
        icons: ICONS,
        links,
        errors,
        saved,
    };
    render_with_status(status, &page)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(order: &str, icon: &str, url: &str, label: &str) -> LinkRow {
        LinkRow {
            order: order.to_owned(),
            icon: icon.to_owned(),
            url: url.to_owned(),
            label: label.to_owned(),
        }
    }

    #[test]
    fn rows_are_sorted_and_blank_rows_dropped() {
        let strings = |values: [&str; 4]| values.map(ToOwned::to_owned).to_vec();
        let form = ProfileForm {
            link_order: strings(["2", "", "", "1"]),
            link_icon: strings(["github", "", "signal", "x"]),
            link_url: strings(["https://a.example", "", "", "https://b.example"]),
            link_label: strings(["", " ", "me.01", ""]),
            ..ProfileForm::default()
        };
        assert_eq!(
            link_rows(&form),
            [
                row("1", "x", "https://b.example", ""),
                row("2", "github", "https://a.example", ""),
                row("", "signal", "", "me.01"),
            ]
        );
    }

    #[test]
    fn links_need_a_known_service_and_a_safe_url_or_label() {
        let check = |rows: &[LinkRow]| {
            let mut errors = Vec::new();
            let links = validate_links(rows, &mut errors);
            (links.len(), errors.len())
        };
        assert_eq!(
            check(&[
                row("1", "website", "https://example.com", ""),
                row("2", "email", "mailto:me@example.com", "me@example.com"),
                row("3", "signal", "", "me.01"),
                row("4", "", "https://removed.example", ""),
            ]),
            (3, 0)
        );
        let mut rows = vec![row("1", "website", "https://example.com", ""); MAX_LINKS];
        rows.push(row("1", "", "https://removed.example", ""));
        assert_eq!(check(&rows), (MAX_LINKS, 0));
        rows.push(row("1", "website", "https://example.com", ""));
        assert_eq!(check(&rows), (0, 1));
        for invalid in [
            row("1", "myspace", "https://example.com", ""),
            row("1", "website", "", ""),
            row("1", "website", "javascript:alert(1)", ""),
            row("1", "website", "https://", ""),
            row("1", "website", "https://exa mple.com", ""),
            row("1", "website", &format!("https://{}", "a".repeat(2048)), ""),
            row("1", "signal", "", &"a".repeat(256)),
            row("1", "signal", "", "a\0"),
        ] {
            assert_eq!(check(std::slice::from_ref(&invalid)).1, 1, "{invalid:?}");
        }
    }
}
