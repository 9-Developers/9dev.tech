//! Home and licenses pages.

use askama::Template;

use super::{PROJECTS, PageResult, Project, render};

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage {
    section: &'static str,
    title: &'static str,
    projects: &'static [Project],
}

#[derive(Template)]
#[template(path = "licenses.html")]
struct LicensesPage {
    section: &'static str,
    title: &'static str,
}

/// Home page.
///
/// # Errors
/// Returns a 500 page if rendering fails.
pub async fn home() -> PageResult {
    render(&HomePage {
        section: "",
        title: "",
        projects: PROJECTS,
    })
}

/// Third-party asset licenses.
///
/// # Errors
/// Returns a 500 page if rendering fails.
pub async fn licenses() -> PageResult {
    render(&LicensesPage {
        section: "",
        title: "Open-source licenses",
    })
}
