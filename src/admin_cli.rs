//! Interactive creation of admin accounts.

use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use sqlx::PgPool;

use crate::{
    Error, Result,
    database::{create_admin, get_author},
    page::validation::{NAME_MAX, required_error, slug_error, slugify},
};

/// Prompt for a password and create an admin with an author profile.
///
/// # Errors
/// Returns an error for an invalid or taken username, unusable terminal input, or a failed query.
pub async fn create(pool: &PgPool, username: &str) -> Result<()> {
    if username.trim() != username
        || username.chars().any(char::is_control)
        || required_error(username, "Username", NAME_MAX).is_some()
    {
        return Err(Error::Configuration(format!(
            "username must be 1-{NAME_MAX} characters with no control characters or surrounding whitespace"
        )));
    }
    let slug = slugify(username);
    if let Some(error) = slug_error(&slug, NAME_MAX) {
        return Err(Error::Configuration(format!(
            "username must make a valid author page address: {error}"
        )));
    }

    let name = if let Some(author) = get_author(pool, &slug).await? {
        println!("Using the existing author profile '{}'.", author.name);
        author.name
    } else {
        let name = inquire::Text::new("Author name shown on posts:")
            .with_default(username)
            .prompt()
            .map_err(|_| Error::System("could not read the author name".to_owned()))?;
        let name = name.trim().to_owned();
        if let Some(error) = required_error(&name, "Author name", NAME_MAX) {
            return Err(Error::Configuration(error));
        }
        name
    };
    let hash = hash_password(&prompt_password()?)?;

    create_admin(pool, username, &hash, &slug, &name)
        .await
        .map_err(|error| match error.unique_constraint() {
            Some("admin_users_username_key") => {
                Error::System("an admin with this username already exists".to_owned())
            }
            Some("admin_users_author_id_key") => {
                Error::System(format!("the author '{slug}' already belongs to an admin"))
            }
            _ => error,
        })?;
    println!("Created admin '{username}' with the author page /author/{slug}.");
    Ok(())
}

fn prompt_password() -> Result<String> {
    let password = inquire::Password::new("New password:")
        .with_custom_confirmation_message("Confirm password:")
        .prompt()
        .map_err(|_| {
            Error::System("could not read a confirmed password from the terminal".to_owned())
        })?;
    if password.trim().is_empty() {
        return Err(Error::Configuration(
            "password must not be blank".to_owned(),
        ));
    }
    Ok(password)
}

/// Hash a password with Argon2id and a random salt.
///
/// # Errors
/// Returns [`Error::System`] if hashing fails.
pub fn hash_password(password: &str) -> Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|hash| hash.to_string())
        .map_err(|_| Error::System("could not hash the password".to_owned()))
}
