//! Limits and checks for admin forms. Each check returns a message to show next to the field.

pub const NAME_MAX: usize = 127;
pub const TITLE_MAX: usize = 255;
pub const PREVIEW_MAX: usize = 512;
/// An application limit, in bytes, to bound Markdown rendering and storage.
pub const MARKDOWN_MAX_BYTES: usize = 65_535;

/// Check optional text against its column's limit.
pub fn text_error(value: &str, label: &str, max_chars: usize) -> Option<String> {
    if value.contains('\0') {
        Some(format!("{label} cannot contain null characters."))
    } else if value.chars().count() > max_chars {
        Some(format!("{label} must be at most {max_chars} characters."))
    } else {
        None
    }
}

/// Check text that cannot be blank.
pub fn required_error(value: &str, label: &str, max_chars: usize) -> Option<String> {
    if value.trim().is_empty() {
        Some(format!("{label} is required."))
    } else {
        text_error(value, label, max_chars)
    }
}

/// Check that a slug is a single, canonical path segment.
pub fn slug_error(value: &str, max_chars: usize) -> Option<String> {
    let valid = value.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    if valid {
        text_error(value, "Slug", max_chars)
    } else {
        Some("Use lowercase letters and numbers separated by single hyphens.".to_owned())
    }
}

/// Check Markdown that may be blank.
pub fn markdown_error(value: &str, label: &str) -> Option<String> {
    if value.contains('\0') {
        Some(format!("{label} cannot contain null characters."))
    } else if value.len() > MARKDOWN_MAX_BYTES {
        Some(format!(
            "{label} must be at most {MARKDOWN_MAX_BYTES} bytes."
        ))
    } else {
        None
    }
}

/// Use the submitted slug, or generate one from a name if it is blank.
pub fn slug_or_generated(slug: &str, name: &str) -> String {
    match slug.trim() {
        "" => slugify(name),
        slug => slug.to_owned(),
    }
}

/// Reduce text to ASCII letters and numbers separated by hyphens. Can be empty.
pub fn slugify(text: &str) -> String {
    text.to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_single_canonical_path_segments() {
        for slug in ["post", "post-123", "2026", "a-b-c", &"a".repeat(255)] {
            assert_eq!(slug_error(slug, TITLE_MAX), None, "{slug}");
        }
        for slug in [
            "",
            "-a",
            "a-",
            "a--b",
            "A",
            "é",
            "a b",
            "a/",
            "a\\b",
            "a?b",
            "a#b",
            "a%20b",
            "..",
            "a\0",
            &"a".repeat(256),
        ] {
            assert!(slug_error(slug, TITLE_MAX).is_some(), "{slug}");
        }
    }

    #[test]
    fn generated_slugs_are_valid_or_empty() {
        for (text, slug) in [
            ("I hate Title Case!", "i-hate-title-case"),
            ("  --C++ & Rust--  ", "c-rust"),
            ("🦀", ""),
        ] {
            assert_eq!(slugify(text), slug);
        }
        assert_eq!(slug_or_generated(" custom ", "Name"), "custom");
        assert_eq!(slug_or_generated(" ", "Name"), "name");
    }

    #[test]
    fn limits_match_postgres_characters_and_markdown_bytes() {
        assert_eq!(text_error(&"🦀".repeat(255), "Title", TITLE_MAX), None);
        assert!(text_error(&"🦀".repeat(256), "Title", TITLE_MAX).is_some());
        assert!(text_error("a\0b", "Title", TITLE_MAX).is_some());
        assert!(required_error(" ", "Title", TITLE_MAX).is_some());
        assert_eq!(markdown_error(&"a".repeat(65_535), "Body"), None);
        assert!(markdown_error(&"🦀".repeat(16_384), "Body").is_some());
    }
}
