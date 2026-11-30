//! Setting up MangoHud so the daemon can read game frame rates: a marked block
//! at the end of the user's MangoHud config turns its logging on and points it
//! at the folder the daemon watches. Everything else in the config is kept.
//!
//! The block can also make the overlay fully transparent. `no_display` is no
//! use for that, as MangoHud stops logging when told not to draw. MangoHud
//! rereads its config when the file changes, so this works in a running game.

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::paths;
use anyhow::{Context, bail};

const BEGIN: &str = "# >>> YaeDock: send game frame rates to the phone (managed by `yaedock fps`)";
const END: &str = "# <<< YaeDock";
/// Draws the overlay without any colour: it still logs, but nothing shows.
const TRANSPARENT: &str = "alpha=0\nbackground_alpha=0\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    NotInstalled,
    Off,
    On,
}

pub fn config_path() -> anyhow::Result<PathBuf> {
    let base = match env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env::var_os("HOME").context("HOME is not set")?).join(".config"),
    };
    Ok(base.join("MangoHud/MangoHud.conf"))
}

/// Whether MangoHud is installed: its launcher on `PATH`, or its Vulkan layer.
fn installed() -> bool {
    let on_path = env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|dir| dir.join("mangohud").is_file()));
    let home_layers =
        env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/vulkan/implicit_layer.d"));
    let layer = [
        "/usr/share/vulkan/implicit_layer.d".into(),
        "/etc/vulkan/implicit_layer.d".into(),
    ]
    .into_iter()
    .chain(home_layers)
    .any(|dir: PathBuf| {
        fs::read_dir(dir).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("MangoHud"))
        })
    });
    on_path || layer
}

pub fn state() -> State {
    match (overlay_visible().is_some(), installed()) {
        (true, _) => State::On,
        (false, true) => State::Off,
        (false, false) => State::NotInstalled,
    }
}

/// Whether the overlay shows on the PC, or `None` while game frame rates are off.
pub fn overlay_visible() -> Option<bool> {
    // A block from an older version that logs to another folder counts as
    // off, so turning it on again rewrites it.
    let logs = paths::mangohud_logs().ok()?;
    let logs = logs.to_string_lossy();
    let text = config_path()
        .and_then(|p| Ok(fs::read_to_string(p)?))
        .ok()?;
    [true, false]
        .into_iter()
        .find(|&visible| text.contains(&block(&logs, visible)))
}

/// Shows or hides the overlay on the PC, which games pick up straight away.
pub fn set_overlay_visible(visible: bool) -> anyhow::Result<()> {
    match overlay_visible() {
        None => bail!("Game frame rates are off; turn them on first"),
        Some(current) if current == visible => Ok(()),
        Some(_) => write_block(visible).map(|_| ()),
    }
}

/// Whether the config hides the overlay, which stops MangoHud from logging.
pub fn overlay_hidden() -> bool {
    config_path()
        .and_then(|p| Ok(fs::read_to_string(p)?))
        .is_ok_and(|text| {
            without_block(&text)
                .lines()
                .any(|l| l.trim() == "no_display" || l.trim() == "no_display=1")
        })
}

/// What `yaedock fps` was last told, beside YaeDock's own config: `on`,
/// `hidden` (on, with the overlay hidden) or `off`. With it, a block that
/// another program removed can be put back.
fn intent_path() -> anyhow::Result<PathBuf> {
    Ok(paths::config_dir()?.join("fps"))
}

/// Remembers that frame rates are on, with the overlay shown or hidden, or off (None).
fn save_intent(visible: Option<bool>) {
    let text = match visible {
        Some(true) => "on\n",
        Some(false) => "hidden\n",
        None => "off\n",
    };
    if let Ok(path) = intent_path() {
        let _ = paths::write_private(&path, text.as_bytes());
    }
}

/// The overlay's visibility wanted by `intent`, or None if frame rates should be off.
fn wanted(intent: &str) -> Option<bool> {
    match intent.trim() {
        "on" => Some(true),
        "hidden" => Some(false),
        _ => None,
    }
}

/// Whether to put the block back into `config`, which lacks it, and with the
/// overlay shown or hidden. With no `intent` saved yet (frame rates turned on
/// before it was), a config that still logs into YaeDock's folder `logs`
/// counts as on: another program rewrote it, keeping YaeDock's settings.
fn to_restore(config: &str, intent: Option<&str>, logs: &str) -> Option<bool> {
    match intent {
        Some(intent) => wanted(intent),
        None => {
            let folder = format!("output_folder={logs}");
            config
                .lines()
                .any(|line| line.trim() == folder)
                .then_some(true)
        }
    }
}

/// Puts the YaeDock block back when frame rates were turned on but the block
/// is gone, as when GOverlay saves the MangoHud config from scratch. Returns
/// whether it did. `yaedock fps off` is the way to turn frame rates off.
pub fn restore() -> anyhow::Result<bool> {
    let intent = intent_path()?;
    if let Some(visible) = overlay_visible() {
        // Turned on before YaeDock remembered it: remember it now.
        if !intent.exists() {
            save_intent(Some(visible));
        }
        return Ok(false);
    }
    let config = fs::read_to_string(config_path()?).unwrap_or_default();
    let logs = paths::mangohud_logs()?;
    let saved = fs::read_to_string(&intent).ok();
    match to_restore(&config, saved.as_deref(), &logs.to_string_lossy()) {
        Some(visible) if installed() => write_block(visible).map(|_| true),
        _ => Ok(false),
    }
}

/// Adds (or refreshes) the YaeDock block. Returns the config's path.
pub fn enable() -> anyhow::Result<PathBuf> {
    write_block(overlay_visible().unwrap_or(true))
}

fn write_block(visible: bool) -> anyhow::Result<PathBuf> {
    let path = config_path()?;
    let logs = paths::mangohud_logs()?;
    fs::create_dir_all(&logs)?;
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut text = without_block(&existing).trim_end().to_string();
    if !text.is_empty() {
        text.push_str("\n\n");
    }
    text.push_str(&block(&logs.to_string_lossy(), visible));
    fs::create_dir_all(path.parent().context("config path has no folder")?)?;
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    save_intent(Some(visible));
    Ok(path)
}

/// Removes the YaeDock block, leaving the rest of the config as it was.
pub fn disable() -> anyhow::Result<PathBuf> {
    let path = config_path()?;
    let existing =
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut text = without_block(&existing).trim_end().to_string();
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    save_intent(None);
    Ok(path)
}

/// Where `yaedock fps reset` gets a fresh MangoHud config: the copy in the
/// repository, so it can be improved without a release.
const FRESH_URL: &str = "https://raw.githubusercontent.com/DragonEmperor9480/yaedock/master/packaging/mangohud/MangoHud.conf";

/// The same config as this version was built with, for when GitHub can't be reached.
const FRESH: &str = include_str!("../../../packaging/mangohud/MangoHud.conf");

/// Where a fresh config came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fresh {
    GitHub,
    BuiltIn,
}

/// The fresh config from GitHub, or the built-in copy.
fn fresh() -> (String, Fresh) {
    let downloaded = crate::update::agent(std::time::Duration::from_secs(15))
        .get(FRESH_URL)
        .header("User-Agent", crate::update::user_agent())
        .call()
        .and_then(|response| response.into_body().read_to_string());
    match downloaded {
        Ok(text) if looks_like_config(&text) => (text, Fresh::GitHub),
        _ => (FRESH.to_string(), Fresh::BuiltIn),
    }
}

/// Whether `text` is a MangoHud config, and not, say, an error page.
fn looks_like_config(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains('<') && text.lines().any(|line| line.trim() == "fps")
}

/// Replaces the MangoHud config with a fresh one, keeping the old one as a
/// backup. If game frame rates were on, the YaeDock block goes back at the
/// end, with the overlay shown or hidden as before. Returns the config's path,
/// the backup's (if there was a config), and where the fresh one came from.
pub fn reset() -> anyhow::Result<(PathBuf, Option<PathBuf>, Fresh)> {
    let path = config_path()?;
    let visible = overlay_visible();
    let (text, from) = fresh();
    let backup = back_up(&path)?;
    fs::create_dir_all(path.parent().context("config path has no folder")?)?;
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    if let Some(visible) = visible {
        write_block(visible)?;
    }
    Ok((path, backup, from))
}

/// Moves `path` to the first free `<name>.bak`, `<name>.bak.2`, … beside it.
fn back_up(path: &std::path::Path) -> anyhow::Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let name = path.file_name().context("config path has no name")?;
    let backup = (1..)
        .map(|n| {
            let mut file = name.to_os_string();
            file.push(if n == 1 {
                ".bak".into()
            } else {
                format!(".bak.{n}")
            });
            path.with_file_name(file)
        })
        .find(|candidate| !candidate.exists())
        .expect("a free name");
    fs::rename(path, &backup).with_context(|| format!("moving {}", path.display()))?;
    Ok(Some(backup))
}

fn block(logs: &str, visible: bool) -> String {
    // Later lines win in MangoHud's config, so this block goes at the end.
    // log_duration=0 logs until the game closes, overriding a benchmark length
    // set elsewhere in the config (GOverlay, for example, sets 30 s).
    let overlay = if visible { "" } else { TRANSPARENT };
    format!(
        "{BEGIN}\nautostart_log=1\nlog_duration=0\nlog_interval=100\noutput_folder={logs}\n{overlay}{END}\n"
    )
}

/// The config without the YaeDock block.
fn without_block(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in text.lines() {
        if line == BEGIN {
            inside = true;
        } else if inside && line == END {
            inside = false;
        } else if !inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_and_removes_only_its_own_block() {
        let user = "fps\nframe_timing\nposition=top-left\n";
        let with = format!(
            "{}\n\n{}",
            user.trim_end(),
            block("/run/user/1000/yaedock/mangohud", true)
        );
        assert!(with.contains("autostart_log=1"));
        assert!(with.contains("log_duration=0"));
        assert!(with.starts_with("fps\nframe_timing"));
        assert_eq!(without_block(&with).trim_end(), user.trim_end());
        // Adding twice still leaves a single block.
        let twice = format!(
            "{}\n\n{}",
            without_block(&with).trim_end(),
            block("/x", true)
        );
        assert_eq!(twice.matches(BEGIN).count(), 1);
    }

    #[test]
    fn remembers_what_yaedock_fps_was_told() {
        assert_eq!(wanted("on\n"), Some(true));
        assert_eq!(wanted("hidden"), Some(false));
        assert_eq!(wanted("off\n"), None);
        // Never set: nothing to put back.
        assert_eq!(wanted(""), None);
    }

    #[test]
    fn puts_back_what_another_program_dropped() {
        let logs = "/home/u/.cache/yaedock/mangohud";
        // GOverlay wrote the config again, keeping YaeDock's folder.
        let goverlay = format!("fps_limit=0\noutput_folder={logs}\nautostart_log=1\n");
        assert_eq!(to_restore(&goverlay, None, logs), Some(true));
        assert_eq!(to_restore(&goverlay, Some("hidden\n"), logs), Some(false));
        // Turned off with `yaedock fps off`: left alone, whatever the config says.
        assert_eq!(to_restore(&goverlay, Some("off\n"), logs), None);
        // Never turned on, and logging somewhere else.
        assert_eq!(to_restore("output_folder=/tmp\n", None, logs), None);
    }

    #[test]
    fn a_hidden_overlay_keeps_logging_and_comes_out_with_the_block() {
        let hidden = block("/x", false);
        assert!(hidden.contains("alpha=0\nbackground_alpha=0\n"));
        assert!(hidden.contains("autostart_log=1"));
        assert!(!hidden.contains("no_display"));
        assert!(!block("/x", true).contains("alpha"));
        // Each state is told apart from the other.
        assert!(!hidden.contains(&block("/x", true)));
        let config = format!("fps\n\n{hidden}");
        assert_eq!(without_block(&config).trim_end(), "fps");
    }

    #[test]
    fn the_built_in_fresh_config_is_a_config() {
        assert!(looks_like_config(FRESH));
        assert!(!FRESH.contains(BEGIN));
        assert!(!looks_like_config("<html>404: Not Found</html>"));
        assert!(!looks_like_config(""));
    }

    #[test]
    fn a_reset_keeps_each_old_config() {
        let dir = std::env::temp_dir().join(format!("yaedock-mangohud-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let config = dir.join("MangoHud.conf");
        assert_eq!(back_up(&config).unwrap(), None);
        fs::write(&config, "first").unwrap();
        assert_eq!(
            back_up(&config).unwrap(),
            Some(dir.join("MangoHud.conf.bak"))
        );
        fs::write(&config, "second").unwrap();
        assert_eq!(
            back_up(&config).unwrap(),
            Some(dir.join("MangoHud.conf.bak.2"))
        );
        assert!(!config.exists());
        assert_eq!(
            fs::read_to_string(dir.join("MangoHud.conf.bak")).unwrap(),
            "first"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
