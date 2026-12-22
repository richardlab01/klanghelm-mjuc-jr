//! Static build info for Klanghelm Mjuc Jr.

pub const BUILD_VERSION: &str  = "v1.4.21";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "58546f8226f2";
pub const BUILD_TIMESTAMP: u64 = 1721205876;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Klanghelm Mjuc Jr", BUILD_VERSION, BUILD_CHANNEL)
}
