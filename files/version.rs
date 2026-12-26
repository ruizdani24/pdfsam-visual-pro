//! Static build info for Pdfsam Visual Pro.

pub const BUILD_VERSION: &str  = "v2.2.18";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "7dcae4356c41";
pub const BUILD_TIMESTAMP: u64 = 1739257571;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Pdfsam Visual Pro", BUILD_VERSION, BUILD_CHANNEL)
}
