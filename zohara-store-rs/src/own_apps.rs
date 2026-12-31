//! Zohara's own apps, for the "Zohara apps" section on Home.
//!
//! Only the ones a person can choose to add: what every Zohara computer already has (Settings, this Store, Welcome,
//! snapshots, voice typing) is not here, nor are parts of the desktop. Which of them show up depends on the update channel
//! the computer follows, so the section never offers something that cannot be installed. An app that was announced shows
//! before its package exists, and says so.
//!
//! The Store installs and removes them; Settings keeps them up to date (`docs/APP-UPDATES.md`).

use std::collections::HashSet;
use std::process::{Command, Stdio};

use crate::app_info::{AppCategory, AppInfo, AppSource};

pub const TITLE: &str = "Zohara apps";
pub const SUBTITLE: &str = "Made for Zohara OS. Settings keeps them up to date";

struct OwnApp {
    package: &'static str,
    name: &'static str,
    description: &'static str,
    icon: &'static str,
    category: AppCategory,
    /// Shown even while no channel has it.
    announced: bool,
}

const APPS: [OwnApp; 4] = [
    OwnApp {
        package: "zohara-calendar",
        name: "Zohara Calendar",
        description: "Your events and reminders, with Hijri dates",
        icon: "zohara-store-calendar",
        category: AppCategory::Productivity,
        announced: true,
    },
    OwnApp {
        package: "zohara-linkd",
        name: "Zohara Link",
        description: "Your Android phone's files and clipboard. Turn it on in Settings",
        icon: "zohara-settings-link",
        category: AppCategory::Utilities,
        announced: false,
    },
    OwnApp {
        package: "zohara-agent",
        name: "Zohara Agent",
        description: "An AI assistant that can control this computer when you allow it",
        icon: "zohara-settings-agent",
        category: AppCategory::Utilities,
        announced: false,
    },
    OwnApp {
        package: "zohara-terminal",
        name: "Zohara Terminal",
        description: "A terminal with tabs, split panes and SSH",
        icon: "zohara-store-terminal",
        category: AppCategory::Development,
        announced: false,
    },
];

impl OwnApp {
    fn info(&self) -> AppInfo {
        AppInfo {
            id: self.package.into(),
            name: self.name.into(),
            publisher: "Zohara".into(),
            description: self.description.into(),
            icon_name: self.icon.into(),
            source: AppSource::Pacman,
            package_name: self.package.into(),
            category: self.category.clone(),
            rating: 0.0,
        }
    }
}

/// The app a package name stands for, if it is one of these.
pub fn info(package: &str) -> Option<AppInfo> {
    APPS.iter().find(|a| a.package == package).map(OwnApp::info)
}

pub fn is_own(package: &str) -> bool {
    APPS.iter().any(|a| a.package == package)
}

/// What a card offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Get, or Remove when it is installed.
    Ready,
    /// Announced, but the update channel does not have it.
    NotYet,
    /// There is no list of Zohara's packages on this computer, as on a fresh install before the first update check.
    NoLists,
}

impl State {
    /// Why there is nothing to press; `None` when there is.
    pub fn reason(self) -> Option<&'static str> {
        match self {
            State::Ready => None,
            State::NotYet => Some("Not available yet"),
            State::NoLists => Some("Check for updates in Settings first"),
        }
    }
}

/// Zohara packages in `pacman -Sl` output (`repository name version …`); `None` when no Zohara repository has a list here.
/// The first repository with a name is the one pacman installs from, so a name that somebody else's repository has first is
/// not ours.
pub fn offered_from(lists: &str) -> Option<HashSet<String>> {
    let (mut seen, mut ours, mut known) = (HashSet::new(), HashSet::new(), false);
    for line in lists.lines() {
        let mut f = line.split_whitespace();
        let (Some(repository), Some(name)) = (f.next(), f.next()) else { continue };
        let zohara = repository.starts_with("zohara");
        known |= zohara;
        if is_own(name) && seen.insert(name) && zohara {
            ours.insert(name.to_string());
        }
    }
    known.then_some(ours)
}

/// Reads the package lists already on this computer. Call it off the UI thread.
pub fn offered() -> Option<HashSet<String>> {
    let out = Command::new("pacman").arg("-Sl").env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    offered_from(&String::from_utf8_lossy(&out.stdout))
}

/// The cards of the section, in order.
pub fn shelf(offered: Option<&HashSet<String>>, installed: impl Fn(&str) -> bool) -> Vec<(AppInfo, State)> {
    APPS.iter()
        .filter_map(|a| {
            let state = if installed(a.package) || offered.is_some_and(|o| o.contains(a.package)) {
                State::Ready
            } else if !a.announced {
                return None;
            } else if offered.is_some() {
                State::NotYet
            } else {
                State::NoLists
            };
            Some((a.info(), state))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The Zohara packages of the two channels on 2026-12-26.
    const STABLE: &str = "core glibc 2-1 [installed]\nzohara-stable zohara-keyring 1-1\nzohara-stable zohara-linkd 1-1\nzohara-stable zohara-settings 1-1 [installed]\nzohara-stable zohara-store 1-1 [installed]\n";
    const ALPHA: &str = "zohara-alpha zohara-agent 1-1\nzohara-alpha zohara-ai 1-1\nzohara-alpha zohara-compositor 1-1\nzohara-alpha zohara-linkd 1-1\nzohara-alpha zohara-terminal 1-1\nzohara-alpha zohara-usermgr 1-1\n";

    fn shown(lists: &str, installed: &[&str]) -> Vec<(String, State)> {
        shelf(offered_from(lists).as_ref(), |p| installed.contains(&p)).into_iter().map(|(a, s)| (a.package_name, s)).collect()
    }
    fn row(p: &str, s: State) -> (String, State) {
        (p.to_string(), s)
    }

    #[test]
    fn each_channel_shows_what_it_has_and_the_announced_calendar() {
        assert_eq!(shown(STABLE, &[]), vec![row("zohara-calendar", State::NotYet), row("zohara-linkd", State::Ready)]);
        assert_eq!(
            shown(ALPHA, &[]),
            vec![row("zohara-calendar", State::NotYet), row("zohara-linkd", State::Ready), row("zohara-agent", State::Ready), row("zohara-terminal", State::Ready)]
        );
    }

    #[test]
    fn the_calendar_can_be_installed_once_the_channel_has_it() {
        let lists = format!("{STABLE}zohara-stable zohara-calendar 0.1.0-1\n");
        assert_eq!(shown(&lists, &[])[0], row("zohara-calendar", State::Ready));
    }

    #[test]
    fn an_installed_app_stays_removable_after_changing_the_channel() {
        assert!(shown(STABLE, &["zohara-agent"]).contains(&row("zohara-agent", State::Ready)));
        assert_eq!(shown("", &["zohara-calendar"]), vec![row("zohara-calendar", State::Ready)]);
    }

    #[test]
    fn without_lists_it_says_to_check_for_updates_first() {
        assert_eq!(offered_from("core glibc 2-1\n"), None);
        assert_eq!(shown("", &[]), vec![row("zohara-calendar", State::NoLists)]);
        assert!(State::NoLists.reason().is_some() && State::NotYet.reason().is_some() && State::Ready.reason().is_none());
    }

    #[test]
    fn a_package_of_the_same_name_from_somebody_else_is_not_ours() {
        assert_eq!(offered_from("chaotic-aur zohara-calendar 9-1\nzohara-stable zohara-calendar 1-1\n"), Some(HashSet::new()));
        assert_eq!(shown("zohara-stable zohara-store 1-1\nchaotic-aur zohara-agent 9-1\n", &[]), vec![row("zohara-calendar", State::NotYet)]);
    }

    #[test]
    fn what_every_computer_has_is_not_listed() {
        for p in ["zohara-settings", "zohara-store", "zohara-welcome", "zohara-snapshots", "zohara-voice", "zohara-keyring", "zohara-compositor"] {
            assert!(!is_own(p) && info(p).is_none(), "{p}");
        }
        for a in &APPS {
            assert!(!crate::pacman_updates::shipped().contains(a.package), "{} ships with Zohara", a.package);
            assert!(crate::updates::safe_name(a.package));
        }
    }

    #[test]
    fn the_icons_that_come_with_the_store_are_in_its_package() {
        let root = env!("CARGO_MANIFEST_DIR");
        let pkgbuild = std::fs::read_to_string(format!("{root}/PKGBUILD")).unwrap();
        for a in APPS.iter().filter(|a| a.icon.starts_with("zohara-store-")) {
            assert!(std::path::Path::new(&format!("{root}/data/{}.svg", a.icon)).is_file(), "{}", a.icon);
            assert!(pkgbuild.contains(&format!("data/{}.svg", a.icon)), "{}", a.icon);
        }
        assert_eq!(info("zohara-terminal").unwrap().icon_name, "zohara-store-terminal");
    }
}
