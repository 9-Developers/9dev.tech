//! Server telemetry identity and exported application log targets.

use nine_dev_site_lib::telemetry::Telemetry;

use crate::{Error, Result};

pub const LIFECYCLE_TARGET: &str = "nine_dev_tech::lifecycle";
/// Admin actions on posts, with the admin's username.
pub const AUDIT_TARGET: &str = "nine_dev_tech::audit";

pub fn init() -> Result<Telemetry> {
    // Lower-level database errors may contain query data. Export only bounded
    // request events (the library default) and reviewed application targets.
    Telemetry::init(
        "9dev.tech",
        env!("CARGO_PKG_VERSION"),
        &[LIFECYCLE_TARGET, AUDIT_TARGET, "nine_dev_tech::auth"],
    )
    .map_err(|error| Error::Configuration(error.to_string()))
}
