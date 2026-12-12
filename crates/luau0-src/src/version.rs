use crate::error::BuildError;

/// Extracts the Luau release from a package version such as `0.24.750+luau750`.
pub(crate) fn package_tag(version: &str) -> Result<u32, BuildError> {
    let Some((_, tag)) = version.split_once("+luau") else {
        return Err(BuildError::InvalidVersion(version.to_string()));
    };
    let Ok(tag) = tag.parse::<u32>() else {
        return Err(BuildError::InvalidVersion(version.to_string()));
    };
    Ok(tag)
}

/// Extracts the Luau release from a `VERSION` file such as `0.750`.
pub(crate) fn vendor_tag(version: &str) -> Result<u32, BuildError> {
    let Some(tag) = version.strip_prefix("0.") else {
        return Err(BuildError::InvalidVersion(version.to_string()));
    };
    let Ok(tag) = tag.parse::<u32>() else {
        return Err(BuildError::InvalidVersion(version.to_string()));
    };
    Ok(tag)
}

/// Formats a Luau release the way `_VERSION` and the documentation write it.
pub(crate) fn luau_version_string(tag: u32) -> String {
    format!("0.{tag}")
}

#[cfg(test)]
mod tests {
    use super::{luau_version_string, package_tag, vendor_tag};
    use crate::error::BuildError;

    #[test]
    fn package_version_carries_the_tag() {
        assert_eq!(package_tag("0.24.750+luau750").unwrap(), 750);
        assert_eq!(package_tag("1.0.0+luau999").unwrap(), 999);
    }

    #[test]
    fn package_version_without_a_tag_is_rejected() {
        assert!(matches!(
            package_tag("0.24.750"),
            Err(BuildError::InvalidVersion(_))
        ));
        assert!(matches!(
            package_tag("0.24.750+luau"),
            Err(BuildError::InvalidVersion(_))
        ));
        assert!(matches!(
            package_tag("0.24.750+luauabc"),
            Err(BuildError::InvalidVersion(_))
        ));
    }

    #[test]
    fn vendor_version_is_a_luau_release() {
        assert_eq!(vendor_tag("0.750").unwrap(), 750);
        assert!(matches!(
            vendor_tag("750"),
            Err(BuildError::InvalidVersion(_))
        ));
        assert!(matches!(
            vendor_tag("0.abc"),
            Err(BuildError::InvalidVersion(_))
        ));
    }

    #[test]
    fn version_string_matches_luau() {
        assert_eq!(luau_version_string(750), "0.750");
    }
}
