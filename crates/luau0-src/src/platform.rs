/// Whether Luau's native code generator supports the target architecture.
pub(crate) fn supports_codegen(target: &str) -> bool {
    let arch = target.split_once('-').map_or(target, |(arch, _)| arch);
    matches!(arch, "x86_64" | "aarch64")
}

/// The C++ standard library to link, matching what `cc` uses for the compiler.
///
/// `env_value` is injected so the precedence can be tested without mutating the process
/// environment, which Rust 2024 treats as unsafe.
pub(crate) fn cpp_stdlib(
    target: &str,
    host: &str,
    env_value: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let kind = if host == target { "HOST" } else { "TARGET" };
    let underscored = target.replace('-', "_");
    let keys = [
        format!("CXXSTDLIB_{target}"),
        format!("CXXSTDLIB_{underscored}"),
        format!("{kind}_CXXSTDLIB"),
        "CXXSTDLIB".to_string(),
    ];
    for key in keys {
        if let Some(value) = env_value(&key) {
            return Some(value);
        }
    }

    if target.contains("msvc") {
        None
    } else if target.contains("apple") || target.contains("freebsd") || target.contains("openbsd") {
        Some("c++".to_string())
    } else if target.contains("android") {
        Some("c++_shared".to_string())
    } else {
        Some("stdc++".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{cpp_stdlib, supports_codegen};

    fn no_override(_key: &str) -> Option<String> {
        None
    }

    #[test]
    fn stdlib_follows_the_target() {
        assert_eq!(
            cpp_stdlib("aarch64-apple-darwin", "aarch64-apple-darwin", no_override),
            Some("c++".to_string())
        );
        assert_eq!(
            cpp_stdlib(
                "x86_64-unknown-linux-gnu",
                "x86_64-unknown-linux-gnu",
                no_override
            ),
            Some("stdc++".to_string())
        );
        assert_eq!(
            cpp_stdlib(
                "x86_64-pc-windows-msvc",
                "x86_64-pc-windows-msvc",
                no_override
            ),
            None
        );
        assert_eq!(
            cpp_stdlib(
                "aarch64-linux-android",
                "aarch64-linux-android",
                no_override
            ),
            Some("c++_shared".to_string())
        );
    }

    #[test]
    fn stdlib_override_wins() {
        let value = cpp_stdlib("x86_64-unknown-linux-gnu", "aarch64-apple-darwin", |key| {
            (key == "CXXSTDLIB").then(|| "custom".to_string())
        });
        assert_eq!(value, Some("custom".to_string()));
    }

    #[test]
    fn codegen_is_limited_to_supported_arches() {
        assert!(supports_codegen("x86_64-unknown-linux-gnu"));
        assert!(supports_codegen("aarch64-apple-darwin"));
        assert!(!supports_codegen("wasm32-unknown-unknown"));
        assert!(!supports_codegen("i686-pc-windows-msvc"));
    }
}
