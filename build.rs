use nine_dev_site_build::{
    catalog::{
        self,
        Registration::{Directory, File, Revalidate},
    },
    tailwind,
};
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        "migrations",
        "public",
        "src/page/tag.rs",
        "src/style",
        "templates",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }

    let out = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    let public = Path::new("public");
    let faces = [
        ("Mulish", "normal", "fonts/mulish-normal.woff2"),
        ("Mulish", "italic", "fonts/mulish-italic.woff2"),
        (
            "Source Code Pro",
            "normal",
            "fonts/sourcecodepro-normal.woff2",
        ),
        (
            "Source Code Pro",
            "italic",
            "fonts/sourcecodepro-italic.woff2",
        ),
    ]
    .map(|(family, style, source)| tailwind::FontFace {
        family,
        style,
        source,
        weight: "200 900",
    });
    tailwind::write_font_faces(public, Path::new("src/style/fonts.generated.css"), &faces)?;
    tailwind::write_catppuccin_aliases(Path::new("src/style/catppuccin.aliases.css"))?;
    tailwind::compile(
        Path::new("src/style/main.css"),
        &public.join("main.css"),
        &out.join("main.css"),
    )?;

    catalog::write(
        public,
        &out.join("public_assets.rs"),
        &[
            Directory("fonts"),
            Directory("images"),
            File("main.css"),
            File("apple-touch-icon.png"),
            File("favicon-96x96.png"),
            File("favicon.ico"),
            Revalidate("favicon.ico", "/favicon.ico"),
            Revalidate("site.webmanifest", "/site.webmanifest"),
            // The manifest is not a template, so its icons need stable URLs.
            Revalidate(
                "web-app-manifest-192x192.png",
                "/web-app-manifest-192x192.png",
            ),
            Revalidate(
                "web-app-manifest-512x512.png",
                "/web-app-manifest-512x512.png",
            ),
        ],
    )?;

    Ok(())
}
