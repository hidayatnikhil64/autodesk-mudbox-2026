//! Static build info for Autodesk Mudbox 2026.

pub const BUILD_VERSION: &str  = "v4.7.18";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "f357c62f23a2";
pub const BUILD_TIMESTAMP: u64 = 1720139165;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Autodesk Mudbox 2026", BUILD_VERSION, BUILD_CHANNEL)
}
