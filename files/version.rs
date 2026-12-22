//! Static build info for Waves Kramer Pie Compressor.

pub const BUILD_VERSION: &str  = "v4.8.18";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "1ba8c6a0013d";
pub const BUILD_TIMESTAMP: u64 = 1730700308;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Kramer Pie Compressor", BUILD_VERSION, BUILD_CHANNEL)
}
