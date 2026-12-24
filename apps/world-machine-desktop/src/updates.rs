//! Update check against the GitHub Releases API.
//!
//! One request per launch to `api.github.com`, made with the `curl` the
//! operating system ships (see `platform.rs`) so the app carries no HTTP
//! client. A store build (`channel.rs`) never makes it. The request sends
//! nothing about the user beyond what any HTTPS request does; the response
//! is the latest release's tag and page URL. `WORLD_MACHINE_NO_UPDATE_CHECK=1`
//! turns the check off, which the screenshot job and privacy-conscious users
//! rely on. A failed or slow check is silent: Home simply shows no banner.

use std::env;
use std::time::Duration;

use crate::build_info;
use world_machine_desktop::channel;
use world_machine_desktop::platform::{self, Fetch};

pub const DISABLE_ENV: &str = "WORLD_MACHINE_NO_UPDATE_CHECK";
const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/hxddh/world-machine/releases/latest";
const TIMEOUT: Duration = Duration::from_secs(6);

/// A release newer than the running build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub version: String,
    pub url: String,
}

pub fn enabled() -> bool {
    channel::CURRENT.checks_github_for_updates() && env::var_os(DISABLE_ENV).is_none()
}

/// Blocking; run it on the background executor. `None` means "nothing newer
/// or could not tell", which the caller treats the same way.
pub fn check() -> Option<AvailableUpdate> {
    if !enabled() {
        return None;
    }
    let headers = [
        "Accept: application/vnd.github+json".to_string(),
        format!("User-Agent: world-machine/{}", build_info::APP_VERSION),
    ];
    let body = platform::current().fetch(&Fetch {
        url: LATEST_RELEASE_URL,
        headers: &headers,
        timeout: TIMEOUT,
    })?;
    newer_than_current(&body, build_info::release_version(), package_label())
}

/// What the name of this system's package holds, in a release's files
/// (`World-Machine-1.1.0-macOS-…dmg`, `…-Windows-x64-Setup.exe`); none
/// where no package is published, and any release is news.
fn package_label() -> Option<&'static str> {
    match std::env::consts::OS {
        "macos" => Some("-macOS-"),
        "windows" => Some("-Windows-"),
        _ => None,
    }
}

fn newer_than_current(body: &str, current: &str, package: Option<&str>) -> Option<AvailableUpdate> {
    let release: serde_json::Value = serde_json::from_str(body).ok()?;
    let tag = release.get("tag_name")?.as_str()?;
    let url = release.get("html_url")?.as_str()?.to_string();
    if release.get("prerelease").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }
    // A release with nothing to install here is not an update here.
    if let Some(package) = package {
        let assets = release.get("assets")?.as_array()?;
        let name = |asset: &serde_json::Value| Some(asset.get("name")?.as_str()?.to_string());
        if !assets
            .iter()
            .filter_map(name)
            .any(|name| name.contains(package) && !name.contains("-Demo-"))
        {
            return None;
        }
    }
    let candidate = tag.strip_prefix('v').unwrap_or(tag);
    (parse_version(candidate)? > parse_version(current)?).then(|| AvailableUpdate {
        version: candidate.to_string(),
        url,
    })
}

/// `major.minor.patch`, then which pre-release of it: `-pre.N` comes
/// before the release itself, so whoever tries one is told of the release.
fn parse_version(version: &str) -> Option<(u64, u64, u64, u64)> {
    let (core, pre) = match version.split_once('-') {
        Some((core, pre)) => (core, pre.strip_prefix("pre.")?.parse().ok()?),
        None => (version, u64::MAX),
    };
    let mut parts = core.split('.').map(|part| part.parse::<u64>().ok());
    let parsed = (parts.next()??, parts.next()??, parts.next()??, pre);
    parts.next().is_none().then_some(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(tag: &str, prerelease: bool) -> String {
        format!(
            r#"{{"tag_name":"{tag}","prerelease":{prerelease},"html_url":"https://github.com/hxddh/world-machine/releases/tag/{tag}"}}"#
        )
    }

    #[test]
    fn newer_stable_release_is_offered() {
        let update = newer_than_current(&body("v0.3.0", false), "0.2.0", None).unwrap();
        assert_eq!(update.version, "0.3.0");
        assert!(update.url.ends_with("/tag/v0.3.0"));
    }

    #[test]
    fn same_or_older_release_is_not_offered() {
        assert_eq!(
            newer_than_current(&body("v0.2.0", false), "0.2.0", None),
            None
        );
        assert_eq!(
            newer_than_current(&body("v0.1.0", false), "0.2.0", None),
            None
        );
    }

    #[test]
    fn pre_releases_and_garbage_are_ignored() {
        assert_eq!(
            newer_than_current(&body("v0.9.0-pre.1", true), "0.2.0", None),
            None
        );
        assert_eq!(newer_than_current("not json", "0.2.0", None), None);
        assert_eq!(
            newer_than_current(r#"{"tag_name":"nightly"}"#, "0.2.0", None),
            None
        );
    }

    #[test]
    fn a_store_build_never_asks_github() {
        if cfg!(feature = "channel-store") {
            assert!(!enabled());
            assert_eq!(check(), None);
        }
    }

    #[test]
    fn a_pre_release_comes_before_its_release() {
        assert_eq!(parse_version("0.2.0-pre.3"), Some((0, 2, 0, 3)));
        assert_eq!(parse_version("1.10.2"), Some((1, 10, 2, u64::MAX)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
        assert!(newer_than_current(&body("v1.0.0", false), "1.0.0-pre.1", None).is_some());
        assert_eq!(
            newer_than_current(&body("v1.0.0", false), "1.0.1-pre.1", None),
            None
        );
    }

    /// 1.1.0 was published for macOS alone, and told Windows players of it.
    #[test]
    fn a_release_with_no_package_for_this_system_is_not_offered() {
        let release = |names: &[&str]| {
            let assets: Vec<_> = names
                .iter()
                .map(|name| serde_json::json!({ "name": name }))
                .collect();
            serde_json::json!({
                "tag_name": "v1.1.0",
                "prerelease": false,
                "html_url": "https://example.com",
                "assets": assets,
            })
            .to_string()
        };
        let mac = "World-Machine-1.1.0-macOS-x86_64-arm64.dmg";
        let windows = "World-Machine-1.1.0-Windows-x64-Setup.exe";
        let demo = "World-Machine-Demo-1.1.0-macOS-x86_64-arm64.dmg";
        let offered = |names: &[&str], package| {
            newer_than_current(&release(names), "1.0.0", Some(package)).is_some()
        };
        assert!(offered(&[mac], "-macOS-"));
        assert!(!offered(&[mac], "-Windows-"));
        assert!(offered(&[mac, windows], "-Windows-"));
        assert!(!offered(&[demo], "-macOS-"));
    }
}
