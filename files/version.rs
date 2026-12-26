//! Static build info for Serif Webplus X8.

pub const BUILD_VERSION: &str  = "v2.5.11";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "250fbfb6cc88";
pub const BUILD_TIMESTAMP: u64 = 1762909889;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Serif Webplus X8", BUILD_VERSION, BUILD_CHANNEL)
}
