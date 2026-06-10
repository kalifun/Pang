use crate::{error::PangError, safety::rules::is_protected};
use std::path::Path;
mod rules;

pub fn validate(path: &Path) -> Result<(), PangError> {
    if is_protected(path) {
        return Err(PangError::SystemPathProtected(
            path.to_string_lossy().to_string(),
        ));
    }

    // TODO: Whitelist check

    // TODO: Bundle ID protection check
    Ok(())
}
