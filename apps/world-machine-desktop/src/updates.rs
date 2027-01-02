//! Whether there is a newer World Machine: one request to GitHub's releases
//! when the app starts, made with the system's own `curl`. It says nothing
//! about the player beyond what any web request does, and
//! `WORLD_MACHINE_NO_UPDATE_CHECK=1` turns it off. Failing is silent.

use crate::platform;

pub const DISABLE_ENV: &str = "WORLD_MACHINE_NO_UPDATE_CHECK";
const LATEST: &str = "https://api.github.com/repos/hxddh/world-machine/releases/latest";

/// A release newer than the running build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub version: String,
    pub url: String,
}

/// Waits for the answer; ask from a thread that can.
pub fn check() -> Option<AvailableUpdate> {
    if std::env::var_os(DISABLE_ENV).is_some() {
        return None;
    }
    let body = platform::fetch(LATEST, &format!("world-machine/{}", crate::VERSION))?;
    newer_than_current(&body, crate::release_version(), package_labels())
}

const REPO_URL: &str = "https://github.com/hxddh/world-machine/";

/// What the name of this system's package holds, in a release's files
/// (`World-Machine-1.1.0-macOS-…dmg`, `…-Windows-x64-Setup.exe`); none
/// where no package is published, and any release is news.
fn package_labels() -> &'static [&'static str] {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => &["-macOS-", "arm64"],
        ("macos", "x86_64") => &["-macOS-", "x86_64"],
        ("macos", _) => &["-macOS-"],
        ("windows", _) => &["-Windows-"],
        _ => &[],
    }
}

fn newer_than_current(body: &str, current: &str, package: &[&str]) -> Option<AvailableUpdate> {
    let release: serde_json::Value = serde_json::from_str(body).ok()?;
    let tag = release.get("tag_name")?.as_str()?;
    let url = release.get("html_url")?.as_str()?.to_string();
    if !url.starts_with(REPO_URL) {
        return None;
    }
    if release.get("prerelease").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }
    // A release with nothing to install here is not an update here.
    if !package.is_empty() {
        let assets = release.get("assets")?.as_array()?;
        let name = |asset: &serde_json::Value| Some(asset.get("name")?.as_str()?.to_string());
        if !assets
            .iter()
            .filter_map(name)
            .any(|name| package.iter().all(|part| name.contains(part)))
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
        let update = newer_than_current(&body("v0.3.0", false), "0.2.0", &[]).unwrap();
        assert_eq!(update.version, "0.3.0");
        assert!(update.url.ends_with("/tag/v0.3.0"));
    }

    #[test]
    fn same_or_older_release_is_not_offered() {
        assert_eq!(
            newer_than_current(&body("v0.2.0", false), "0.2.0", &[]),
            None
        );
        assert_eq!(
            newer_than_current(&body("v0.1.0", false), "0.2.0", &[]),
            None
        );
    }

    #[test]
    fn pre_releases_and_garbage_are_ignored() {
        assert_eq!(
            newer_than_current(&body("v0.9.0-pre.1", true), "0.2.0", &[]),
            None
        );
        assert_eq!(newer_than_current("not json", "0.2.0", &[]), None);
        assert_eq!(
            newer_than_current(r#"{"tag_name":"nightly"}"#, "0.2.0", &[]),
            None
        );
        assert_eq!(
            newer_than_current(
                r#"{"tag_name":"v9.0.0","prerelease":false,"html_url":"file:///etc/passwd"}"#,
                "0.2.0",
                &[]
            ),
            None
        );
    }

    #[test]
    fn a_pre_release_comes_before_its_release() {
        assert_eq!(parse_version("0.2.0-pre.3"), Some((0, 2, 0, 3)));
        assert_eq!(parse_version("1.10.2"), Some((1, 10, 2, u64::MAX)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
        assert!(newer_than_current(&body("v1.0.0", false), "1.0.0-pre.1", &[]).is_some());
        assert_eq!(
            newer_than_current(&body("v1.0.0", false), "1.0.1-pre.1", &[]),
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
                "html_url": "https://github.com/hxddh/world-machine/releases/tag/v1.1.0",
                "assets": assets,
            })
            .to_string()
        };
        let mac_universal = "World-Machine-1.1.0-macOS-x86_64-arm64.dmg";
        let mac_arm = "World-Machine-4.2.0-macOS-arm64.dmg";
        let windows = "World-Machine-1.1.0-Windows-x64-Setup.exe";
        let offered = |names: &[&str], package: &[&str]| {
            newer_than_current(&release(names), "1.0.0", package).is_some()
        };
        assert!(offered(&[mac_universal], &["-macOS-", "arm64"]));
        assert!(offered(&[mac_universal], &["-macOS-", "x86_64"]));
        assert!(offered(&[mac_arm], &["-macOS-", "arm64"]));
        assert!(!offered(&[mac_arm], &["-macOS-", "x86_64"]));
        assert!(!offered(&[mac_universal], &["-Windows-"]));
        assert!(offered(&[mac_universal, windows], &["-Windows-"]));
    }
}
