//! Catalog and routes for embedded site and shared assets.

use axum::Router;
use include_dir::{Dir, File, include_dir};
use nine_dev_site_lib::{catalog::SiteCatalog, serving};

/// Author pictures, relative to `public/`.
pub const PROFILE_PICTURES: &str = "images/profile";
static PUBLIC: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/public");
pub static CATALOG: SiteCatalog = include!(concat!(env!("OUT_DIR"), "/public_assets.rs"));

pub fn routes() -> Router {
    serving::asset_router(&CATALOG, |source| {
        PUBLIC.get_file(source).map(File::contents)
    })
}

/// Return the immutable URL when a file also has a stable alias.
pub fn static_url(source: &str) -> &'static str {
    find_url(source).unwrap_or("/static/missing")
}

/// Like [`static_url`], for file names that come from the database.
pub fn find_url(source: &str) -> Option<&'static str> {
    CATALOG.by_source(source).map(|entry| entry.url)
}

/// File names that an author's picture can use.
pub fn profile_pictures() -> impl Iterator<Item = &'static str> {
    PUBLIC
        .get_dir(PROFILE_PICTURES)
        .into_iter()
        .flat_map(Dir::files)
        .filter_map(|file| file.path().file_name()?.to_str())
        .filter(|name| find_url(&format!("{PROFILE_PICTURES}/{name}")).is_some())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn paths(dir: &Dir<'_>, out: &mut BTreeSet<String>) {
        out.extend(
            dir.files()
                .map(|file| file.path().to_string_lossy().into_owned()),
        );
        for child in dir.dirs() {
            paths(child, out);
        }
    }

    #[test]
    fn every_public_file_is_registered() {
        let mut embedded = BTreeSet::new();
        paths(&PUBLIC, &mut embedded);
        embedded.retain(|source| !source.ends_with(".DS_Store"));
        for source in embedded {
            assert!(find_url(&source).is_some(), "{source} is not in build.rs");
        }
    }
}
