//! Project pages.

use askama::Template;
use axum::extract::Path;
use nine_dev_site_lib::{
    assets::{Asset, icons},
    icon_link::IconLink,
};

use super::{PageError, PageResult, render};

/// A 9 Developers project.
pub struct Project {
    pub(super) name: &'static str,
    pub(super) slug: &'static str,
    pub(super) summary: &'static str,
    in_development: bool,
    links: &'static [ProjectLink],
    /// Headings and text shown below the summary.
    components: &'static [(&'static str, &'static str)],
}

struct ProjectLink {
    label: &'static str,
    icon: &'static Asset,
    url: &'static str,
}

impl Project {
    pub(super) fn image(&self) -> &'static str {
        crate::static_assets::static_url(&format!("images/project/{}.webp", self.slug))
    }
}

pub static PROJECTS: &[Project] = &[
    Project {
        name: "Yggdrasil",
        slug: "yggdrasil",
        summary: "A suite of Minecraft server (PaperMC) plugins.",
        in_development: true,
        links: &[
            ProjectLink {
                label: "Downloads",
                icon: &icons::DOWNLOAD,
                url: "https://git.9dev.tech/9-Developers/Yggdrasil/releases",
            },
            ProjectLink {
                label: "Code",
                icon: &icons::FORGEJO,
                url: "https://git.9dev.tech/9-Developers/Yggdrasil",
            },
        ],
        components: &[
            (
                "Yggdrasil map",
                "A Minecraft server (PaperMC) plugin that provides world maps. Inspired by Dynmap.",
            ),
            (
                "Yggdrasil web server",
                "A Minecraft server (PaperMC) plugin that provides a web server other plugins can \
                 integrate with. It can host websites, APIs, and websockets.",
            ),
        ],
    },
    Project {
        name: "Hermod",
        slug: "hermod",
        summary: "A self-hosted bot for Twitch and Discord, YouTube, and Twitter.",
        in_development: true,
        links: &[],
        components: &[],
    },
    Project {
        name: "Valorant Randomizer",
        slug: "valorant-randomizer",
        summary: "Valorant agent and weapon randomizer.",
        in_development: false,
        links: &[
            ProjectLink {
                label: "Website",
                icon: &icons::WEBSITE,
                url: "https://www.limpdick.io",
            },
            ProjectLink {
                label: "Code",
                icon: &icons::FORGEJO,
                url: "https://git.9dev.tech/9-Developers/Valorant-Randomizer",
            },
        ],
        components: &[],
    },
];

#[derive(Template)]
#[template(path = "project_index.html")]
struct ProjectIndexPage {
    section: &'static str,
    title: &'static str,
    projects: &'static [Project],
}

#[derive(Template)]
#[template(path = "project.html")]
struct ProjectPage {
    section: &'static str,
    title: &'static str,
    project: &'static Project,
}

/// List of projects.
///
/// # Errors
/// Returns a 500 page if rendering fails.
pub async fn project_index() -> PageResult {
    render(&ProjectIndexPage {
        section: "project",
        title: "Projects",
        projects: PROJECTS,
    })
}

/// A single project.
///
/// # Errors
/// Returns a 404 page for unknown projects, or a 500 page if rendering fails.
pub async fn project(Path(slug): Path<String>) -> PageResult {
    let project = PROJECTS
        .iter()
        .find(|project| project.slug == slug)
        .ok_or(PageError::NotFound)?;
    render(&ProjectPage {
        section: "project",
        title: project.name,
        project,
    })
}
