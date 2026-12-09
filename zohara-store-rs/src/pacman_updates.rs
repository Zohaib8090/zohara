//! Updates for the apps from Chaotic-AUR that the person installed (Brave after a reinstall, VS Code, …).
//!
//! Which apps are the Store's: from Chaotic-AUR (the first repository that has the name), installed on purpose, not one
//! of Zohara's, and not as shipped (`data/shipped-packages.txt`), unless the person removed it once and installed it again.
//! Settings has the same rule in its own code and leaves these alone.
//!
//! Looking uses a private copy of the Chaotic-AUR list, so nothing on the system changes. Updating happens only on the
//! approved day with the system complete: if an app needs a newer system package, nothing is installed and the person is
//! sent to Settings. (What this cannot catch: a library an app needs without saying which version.)

use std::collections::{HashMap, HashSet};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

const SHIPPED: &str = include_str!("../data/shipped-packages.txt");
const REPO: &str = "chaotic-aur";

#[derive(Debug, Clone, PartialEq)]
pub struct ArchUpdate {
    pub name: String,
    pub installed: String,
    pub available: String,
}

pub fn shipped() -> HashSet<&'static str> {
    SHIPPED.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}

/// Packages `/var/log/pacman.log` says were removed at least once.
pub fn removed_once(log: &str) -> HashSet<String> {
    log.lines()
        .filter_map(|l| l.split_once("] [ALPM] removed ")?.1.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// Of the explicitly installed packages, the ones the Store updates. `sl` is `pacman -Sl`.
pub fn stores(explicit: &str, sl: &str, removed: &HashSet<String>) -> HashSet<String> {
    let mut repo: HashMap<&str, &str> = HashMap::new();
    for l in sl.lines() {
        let mut f = l.split_whitespace();
        if let (Some(r), Some(n)) = (f.next(), f.next()) {
            repo.entry(n).or_insert(r);
        }
    }
    let shipped = shipped();
    explicit
        .lines()
        .map(str::trim)
        .filter(|n| !n.starts_with("zohara-") && repo.get(n) == Some(&REPO) && (!shipped.contains(n) || removed.contains(*n)))
        .map(str::to_string)
        .collect()
}

/// `pacman -Qu` lines (`name old -> new`) of the Store's apps. Lines marked `[ignored]` are held by the person.
pub fn updates_from(qu: &str, mine: &HashSet<String>) -> Vec<ArchUpdate> {
    qu.lines()
        .filter(|l| !l.ends_with("[ignored]"))
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let (n, old, arrow, new) = (f.next()?, f.next()?, f.next()?, f.next()?);
            (arrow == "->" && mine.contains(n)).then(|| ArchUpdate { name: n.into(), installed: old.into(), available: new.into() })
        })
        .collect()
}

/// A pacman.conf with the options of `system` and only the Chaotic-AUR repository; `None` if it has none.
pub fn only_store_repo(system: &str) -> Option<String> {
    let mut out = String::new();
    let (mut keep, mut found) = (false, false);
    for line in system.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            keep = t == "[options]" || t == format!("[{REPO}]");
            found |= t == format!("[{REPO}]");
        }
        if keep {
            out.push_str(line);
            out.push('\n');
        }
    }
    found.then_some(out)
}

fn output(program: &str, args: &[&str]) -> String {
    Command::new(program).args(args).env("LC_ALL", "C").stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn mine() -> HashSet<String> {
    let log = std::fs::read_to_string("/var/log/pacman.log").unwrap_or_default();
    stores(&output("pacman", &["-Qeq"]), &output("pacman", &["-Sl"]), &removed_once(&log))
}

/// Looks for newer versions. Slow (network); call off the UI thread.
pub fn check() -> Result<Vec<ArchUpdate>, String> {
    let mine = mine();
    if mine.is_empty() {
        return Ok(Vec::new());
    }
    let Some(conf_text) = std::fs::read_to_string("/etc/pacman.conf").ok().as_deref().and_then(only_store_repo) else { return Ok(Vec::new()) };
    // a private folder nobody else can have planted first (the same helper the AppImage install uses), not a guessable one in /tmp
    let dir = crate::appimage::private_work_dir("check")?;
    let result = (|| {
        std::fs::create_dir_all(dir.join("db")).map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink("/var/lib/pacman/local", dir.join("db/local")).map_err(|e| e.to_string())?;
        let conf = dir.join("pacman.conf");
        std::fs::write(&conf, conf_text).map_err(|e| e.to_string())?;
        let (conf, db) = (conf.to_string_lossy().into_owned(), dir.join("db").to_string_lossy().into_owned());
        // fakeroot can't use pacman's download sandbox; the sync only writes into the private folder.
        let synced = Command::new("fakeroot")
            .args(["--", "pacman", "--disable-sandbox", "--config", &conf, "--dbpath", &db, "--logfile", "/dev/null", "-Sy"])
            .output()
            .map_err(|_| "Checking these apps needs fakeroot, which isn't installed".to_string())?;
        if !synced.status.success() {
            return Err("Couldn't check for app updates from Chaotic-AUR. Are you online?".to_string());
        }
        Ok(updates_from(&output("pacman", &["--config", &conf, "--dbpath", &db, "-Qu"]), &mine))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// What the script says when nothing may be installed before a system update.
const SYSTEM_FIRST: &str = "These apps need a newer system.";
const SYSTEM_FIRST_MESSAGE: &str = "These apps need a newer system, so nothing was changed.\nOpen Zohara Update (the button on this page), update the system, then try again.";

/// Runs as administrator, with the app names as arguments. Exit 5: the system has to be updated first.
const ROOT_SCRIPT: &str = r#"set -f
first() { echo 'These apps need a newer system.'; exit 5; }
grep -q '^# zohara-approved-date:' /etc/pacman.d/mirrorlist || first
pacman -Sy --noconfirm --disable-download-timeout || exit 1
targets="$(pacman -S --needed --print --print-format '%n' -- "$@")" || first
for n in $targets; do
  case " $* " in *" $n "*) continue ;; esac
  if pacman -Qq "$n" >/dev/null 2>&1; then first; fi
done
exec pacman -S --noconfirm --needed --disable-download-timeout -- "$@"
"#;

/// Updates the named apps.
pub fn apply(names: &[String], tx: &Sender<String>) -> Result<(), String> {
    if names.is_empty() {
        return Ok(());
    }
    let mine = mine();
    if names.iter().any(|n| !crate::updates::safe_name(n) || !mine.contains(n)) {
        return Err("An app name looked wrong, so nothing was changed.".into());
    }
    let _ = tx.send(format!("Updating {}…", names.join(", ")));
    let mut c = Command::new("pkexec");
    c.args(["sh", "-c", ROOT_SCRIPT, "sh"]).args(names);
    // Listen to the output, to say in plain words when the script asked for a system update first.
    let (listen, lines) = std::sync::mpsc::channel::<String>();
    let on = tx.clone();
    let relay = std::thread::spawn(move || {
        lines.into_iter().fold(false, |first, l| {
            let first = first || l == SYSTEM_FIRST;
            let _ = on.send(l);
            first
        })
    });
    let result = crate::updates::run_logged(c, &listen);
    drop(listen);
    let system_first = relay.join().unwrap_or(false);
    result.map_err(|e| if system_first { SYSTEM_FIRST_MESSAGE.to_string() } else { e })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(v: &[&str]) -> HashSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_the_persons_own_chaotic_apps_are_the_stores() {
        let explicit = "brave-origin-bin\nclaude-desktop\nvlc\nzohara-store\n";
        let sl = "extra vlc 1\nzohara-alpha zohara-store 1\nchaotic-aur vlc 2\nchaotic-aur brave-origin-bin 1\nchaotic-aur claude-desktop 1\nchaotic-aur somelib 1\n";
        assert_eq!(stores(explicit, sl, &set(&[])), set(&["claude-desktop"]));
        let removed = removed_once("[2026-12-01T10:00:00+0500] [ALPM] removed brave-origin-bin (1:1.0-1)\n");
        assert_eq!(stores(explicit, sl, &removed), set(&["claude-desktop", "brave-origin-bin"]));
    }

    #[test]
    fn newer_versions_of_my_apps_only() {
        let u = updates_from("claude-desktop 1-1 -> 2-1\nmesa 1 -> 2\nheld 1 -> 2 [ignored]\n", &set(&["claude-desktop", "held"]));
        assert_eq!(u, vec![ArchUpdate { name: "claude-desktop".into(), installed: "1-1".into(), available: "2-1".into() }]);
    }

    #[test]
    fn the_script_says_the_sentence_that_is_listened_for() {
        assert!(ROOT_SCRIPT.contains(&format!("echo '{SYSTEM_FIRST}'")));
    }

    #[test]
    fn the_private_configuration_has_only_the_one_repository() {
        let c = only_store_repo("[options]\nArchitecture = auto\n\n[core]\nInclude = /m\n[chaotic-aur]\nInclude = /c\n[multilib]\nInclude = /m\n").unwrap();
        assert!(c.contains("Architecture") && c.contains("Include = /c") && !c.contains("/m"));
        assert!(only_store_repo("[options]\n[core]\n").is_none());
    }

    /// What this computer would be offered. Reads only. `cargo test pacman_updates::tests::check_here -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn check_here() {
        println!("the Store's: {:?}", mine());
        println!("updates: {:?}", check());
    }

    #[test]
    fn the_shipped_list_matches_the_iso_package_list() {
        let Ok(iso) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../zohara-profile/packages.x86_64")) else { return };
        let iso: HashSet<&str> = iso.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        assert_eq!(shipped(), iso, "regenerate data/shipped-packages.txt (here and in zohara-settings)");
    }
}
