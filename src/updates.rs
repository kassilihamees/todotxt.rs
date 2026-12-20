use semver::Version;
use serde::Deserialize;
use std::{sync::mpsc, time::Duration};

const RELEASE_API: &str = "https://api.github.com/repos/kassilihamees/todotxt.rs/releases/latest";
pub const RELEASE_PAGE: &str = "https://github.com/kassilihamees/todotxt.rs/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

#[derive(Default)]
pub struct Notice {
    result: Option<mpsc::Receiver<bool>>,
    available: bool,
}

impl Notice {
    pub fn startup(enabled: bool) -> Self {
        if !enabled {
            return Self::default();
        }
        let (sender, receiver) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("check-release".into())
            .spawn(move || {
                let _ = sender.send(check_release().unwrap_or(false));
            });
        Self {
            result: Some(receiver),
            available: false,
        }
    }

    /// Returns true once when a newer release is discovered.
    pub fn poll(&mut self) -> bool {
        if let Some(result) = &self.result {
            match result.try_recv() {
                Ok(available) => {
                    self.result = None;
                    self.available = available;
                    return available;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.result = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        false
    }

    #[cfg(any(not(windows), feature = "portable-ui"))]
    pub fn available(&self) -> bool {
        self.available
    }
}

fn check_release() -> Result<bool, ureq::Error> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .max_redirects(0)
        .build()
        .new_agent();
    let release: Release = agent
        .get(RELEASE_API)
        .header("User-Agent", "todotxt.rs")
        .header("Accept", "application/vnd.github+json")
        .call()?
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_json()?;
    Ok(is_newer(env!("CARGO_PKG_VERSION"), &release.tag_name))
}

fn is_newer(current: &str, tag: &str) -> bool {
    let Ok(current) = Version::parse(current) else {
        return false;
    };
    let Ok(latest) = Version::parse(tag.strip_prefix('v').unwrap_or(tag)) else {
        return false;
    };
    latest.pre.is_empty() && latest.cmp_precedence(&current).is_gt()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_newer_stable_releases_trigger_notice() {
        assert!(is_newer("0.1.5-dev", "v0.1.5"));
        assert!(is_newer("0.1.5", "v0.1.10"));
        assert!(!is_newer("0.1.5", "v0.1.5+rebuild"));
        assert!(!is_newer("0.1.5", "v0.1.4"));
        assert!(!is_newer("0.1.5", "v0.2.0-beta"));
        assert!(!is_newer("0.1.5", "nightly"));
    }
}
