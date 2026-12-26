//! `%APPDATA%\EmberBar\config.toml`, reloaded whenever it changes on disk.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Global hotkey, e.g. "Alt+Space", "F5", "Ctrl+Shift+K", "Double Ctrl"
    /// (Ctrl pressed twice), or "Win" to open EmberBar instead of the Start menu.
    pub hotkey: String,
    /// Executables (e.g. "chrome.exe") in which the hotkey is released so the
    /// key keeps its normal meaning there.
    pub passthrough: Vec<String>,
    /// Release the hotkey while a fullscreen app or game has focus.
    pub game_mode: bool,
    /// "system", "dark" or "light".
    pub theme: String,
    /// "system" or a hex colour such as "#7C9CFF".
    pub accent: String,
    /// "liquid" (always glass), "auto" (glass when Windows transparency is on) or "solid".
    pub glass: String,
    /// Shadow under the panel: "normal", "soft" or "off".
    pub shadow: String,
    /// Corner shape: "round", "windows" (Windows 11's smaller radius) or "square".
    pub corners: String,
    /// Animate opening, resizing and moving the selection.
    pub animations: bool,
    /// Christmas mode: snow falls over the panel while it's open.
    pub christmas: bool,
    /// Left out of file search: drives ("D:"), folders ("C:\Windows") or
    /// folder names anywhere ("node_modules").
    pub exclude: Vec<String>,
    /// Width of the search panel in DIPs.
    pub width: f32,
    /// How high on the screen it opens: "top", "high", "normal" or "low".
    pub position: String,
    /// Results shown at once while searching; more scroll into view.
    pub max_results: usize,
    /// Pinned and recent items shown when the search box is empty.
    pub max_recent: usize,
    /// Show recent items when the search box is empty.
    pub show_recent: bool,
    /// Start with an empty search box instead of the last search.
    pub clear_on_close: bool,
    /// Close EmberBar after copying a path, ready to paste it somewhere.
    pub close_on_copy: bool,
    /// Markdown file that `note ...` appends to. Empty means
    /// Documents\EmberBar notes.md.
    pub notes: String,
    pub start_with_windows: bool,
    /// Start through Task Scheduler, which is quicker at sign-in.
    pub fast_start: bool,
    /// "auto" (download and install new versions), "notify" (offer them) or "off".
    pub updates: String,
    /// Show an icon in the notification area.
    pub tray: bool,
    /// Key of the web search offered as the last row of every search.
    pub default_web: String,
    /// Words that open a site, file, folder or app: `insta` opens Instagram.
    pub shortcuts: Vec<Shortcut>,
    pub web: Vec<WebSearch>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shortcut {
    /// The word to type.
    pub key: String,
    /// A website (`instagram.com`, `https://...`) or a file, folder or app path.
    pub target: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebSearch {
    pub key: String,
    pub name: String,
    /// `{q}` is replaced with the URL-encoded query.
    pub url: String,
}

impl Default for Config {
    fn default() -> Self {
        let web = |key: &str, name: &str, url: &str| WebSearch { key: key.into(), name: name.into(), url: url.into() };
        Config {
            hotkey: "Alt+Space".into(),
            passthrough: Vec::new(),
            game_mode: true,
            theme: "system".into(),
            accent: "system".into(),
            glass: "liquid".into(),
            shadow: "normal".into(),
            corners: "round".into(),
            animations: true,
            christmas: false,
            exclude: Vec::new(),
            width: 860.0,
            position: "normal".into(),
            max_results: 8,
            max_recent: 8,
            show_recent: true,
            clear_on_close: false,
            close_on_copy: false,
            notes: String::new(),
            start_with_windows: true,
            fast_start: false,
            updates: "notify".into(),
            tray: true,
            default_web: "ddg".into(),
            shortcuts: Vec::new(),
            web: vec![
                web("g", "Google", "https://www.google.com/search?q={q}"),
                web("ddg", "DuckDuckGo", "https://duckduckgo.com/?q={q}"),
                web("yt", "YouTube", "https://www.youtube.com/results?search_query={q}"),
                web("gh", "GitHub", "https://github.com/search?q={q}"),
                web("wiki", "Wikipedia", "https://en.wikipedia.org/w/index.php?search={q}"),
            ],
        }
    }
}

const HEADER: &str = "\
# EmberBar configuration. Saved changes apply the next time EmberBar opens.
# Most of these can also be changed from EmberBar itself: type `settings`.
#
# hotkey       default \"Alt+Space\"; or e.g. \"F5\", \"Ctrl+Shift+K\", \"Double Ctrl\", or \"Win\" to replace the Start menu
# passthrough  apps where the hotkey keeps its normal meaning, e.g. [\"chrome.exe\"]
# game_mode    release the hotkey while a fullscreen game or video has focus
# theme        \"system\" | \"dark\" | \"light\"
# accent       \"system\" or \"#RRGGBB\"
# glass        \"liquid\" | \"auto\" (follow Windows transparency) | \"solid\"
# shadow       \"normal\" | \"soft\" | \"off\"
# corners      \"round\" | \"windows\" (like Windows 11) | \"square\"
# animations   false makes everything appear instantly
# christmas    true makes it snow in the search window
# width        width of the window, 480 to 1200
# position     how high it opens: \"top\" | \"high\" | \"normal\" | \"low\"
# max_results  results shown at once while searching (3 to 14)
# max_recent   pinned and recent items shown when the search box is empty (3 to 14)
# exclude      left out of file search: drives, folders or folder names anywhere,
#              e.g. ['D:', 'C:\\Windows', 'node_modules'] (single quotes keep the \\ as is)
# updates      \"auto\" (install new versions while EmberBar is closed) | \"notify\" | \"off\"
# fast_start   use Task Scheduler to start sooner at sign-in; needs start_with_windows
# tray         show an icon in the notification area
# clear_on_close  open with an empty search box instead of the last search
# close_on_copy   close EmberBar after copying a path (Ctrl+C or Copy path)
# notes        Markdown file that `note ...` appends to, e.g. 'D:\\Vault\\Inbox.md'
# default_web  key of the web search offered under every search, e.g. \"ddg\" or \"g\"
# [[shortcuts]] a word that opens a site, file, folder or app, e.g.
#              key = \"insta\" and target = \"https://instagram.com\".
#              Or type `shortcut insta instagram.com` in EmberBar.
# [[web]]      prefix searches: type `g rust lifetimes`

";

pub fn dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("EmberBar")
}

/// First run after switching from Heimdall, which this app grew out of: start
/// with its settings, pins and history. Its own files stay as they are.
pub fn adopt_heimdall() {
    let new = dir();
    if !new.exists() {
        adopt(&new.with_file_name("Heimdall"), &new);
    }
}

fn adopt(old: &std::path::Path, new: &std::path::Path) {
    if !old.join("config.toml").exists() || std::fs::create_dir_all(new).is_err() {
        return;
    }
    for f in ["config.toml", "history.json"] {
        std::fs::copy(old.join(f), new.join(f)).ok();
    }
    // Heimdall's updates being off says nothing about EmberBar's.
    let cfg = new.join("config.toml");
    if let Ok(s) = std::fs::read_to_string(&cfg) {
        std::fs::write(&cfg, s.replace("\nupdates = \"off\"", "\nupdates = \"notify\"")).ok();
    }
}

#[cfg(test)]
mod adopt_tests {
    #[test]
    fn copies_and_leaves_the_original() {
        let base = std::env::temp_dir().join(format!("emberbar-adopt-{}", std::process::id()));
        let (old, new) = (base.join("Heimdall"), base.join("EmberBar"));
        super::adopt(&old, &new);
        assert!(!new.exists(), "nothing to copy");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("config.toml"), "theme = \"light\"\nupdates = \"off\"\n").unwrap();
        std::fs::write(old.join("history.json"), "{}").unwrap();
        super::adopt(&old, &new);
        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "theme = \"light\"\nupdates = \"notify\"\n");
        assert_eq!(super::Config::default().updates, "notify");
        assert!(std::fs::read_to_string(old.join("config.toml")).unwrap().contains("off"));
        assert!(new.join("history.json").exists() && old.join("config.toml").exists());
        std::fs::remove_dir_all(&base).ok();
    }
}

pub fn path() -> PathBuf {
    dir().join("config.toml")
}

pub struct Loader {
    stamp: Option<SystemTime>,
}

impl Loader {
    pub fn new() -> Self {
        Loader { stamp: None }
    }

    /// Returns a config when the file is new or changed since the last call.
    pub fn poll(&mut self) -> Option<Config> {
        let p = path();
        let stamp = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
        if stamp.is_some() && stamp == self.stamp {
            return None;
        }
        let cfg = match std::fs::read_to_string(&p) {
            Ok(text) => match toml::from_str::<Config>(&text) {
                Ok(c) => c,
                Err(e) => {
                    crate::log(format!("config.toml: {e}"));
                    Config::default()
                }
            },
            Err(_) => {
                let c = Config::default();
                save(&c);
                c
            }
        };
        self.stamp = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
        Some(cfg)
    }
}

pub fn save(c: &Config) {
    std::fs::create_dir_all(dir()).ok();
    if let Ok(body) = toml::to_string_pretty(c) {
        std::fs::write(path(), format!("{HEADER}{body}")).ok();
    }
}

/// "Win" on its own: opens EmberBar instead of the Start menu. That can't be a
/// RegisterHotKey hotkey, so it goes through a keyboard hook instead.
pub fn is_win_key(s: &str) -> bool {
    matches!(s.trim().to_ascii_lowercase().as_str(), "win" | "windows" | "super")
}

/// "Double Ctrl": Ctrl pressed twice in a row.
pub fn is_double_ctrl(s: &str) -> bool {
    let s: String = s.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).collect();
    matches!(s.as_str(), "doublectrl" | "ctrlctrl" | "doublecontrol")
}

/// The key-hook gestures (`winkey::WIN`, `winkey::CTRL`) a hotkey needs, or 0
/// for an ordinary shortcut.
pub fn hook_gesture(s: &str) -> u32 {
    if is_win_key(s) {
        1
    } else if is_double_ctrl(s) {
        2
    } else {
        0
    }
}

/// Parse "Ctrl+Shift+K" into (MOD_* flags, virtual-key code).
pub fn parse_hotkey(s: &str) -> Option<(u32, u32)> {
    const MOD_ALT: u32 = 1;
    const MOD_CONTROL: u32 = 2;
    const MOD_SHIFT: u32 = 4;
    const MOD_WIN: u32 = 8;
    let mut mods = 0;
    let mut vk = None;
    for part in s.split('+').map(|p| p.trim().to_ascii_lowercase()) {
        match part.as_str() {
            "alt" => mods |= MOD_ALT,
            "ctrl" | "control" => mods |= MOD_CONTROL,
            "shift" => mods |= MOD_SHIFT,
            "win" | "super" => mods |= MOD_WIN,
            key => vk = key_code(key),
        }
    }
    vk.map(|v| (mods, v))
}

/// The reverse of `parse_hotkey`, for a key combination the user just pressed.
/// Returns None for keys that would make a poor global hotkey: a letter, digit
/// or Space on its own would stop working everywhere else.
pub fn hotkey_name(mods: u32, vk: u32) -> Option<String> {
    let key = match vk {
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x41..=0x5A | 0x30..=0x39 => (vk as u8 as char).to_string(),
        _ => KEYS.iter().find(|(_, v)| *v == vk)?.0.to_string(),
    };
    let plain_ok = matches!(vk, 0x70..=0x87 | 0x13 | 0x91 | 0x2D);
    if mods == 0 && !plain_ok {
        return None;
    }
    let mut out = String::new();
    for (bit, name) in [(2, "Ctrl"), (1, "Alt"), (4, "Shift"), (8, "Win")] {
        if mods & bit != 0 {
            out.push_str(name);
            out.push('+');
        }
    }
    out.push_str(&key);
    Some(out)
}

/// Named keys, spelled the way `hotkey_name` writes them.
const KEYS: &[(&str, u32)] = &[
    ("Space", 0x20),
    ("Enter", 0x0D),
    ("Tab", 0x09),
    ("`", 0xC0),
    (";", 0xBA),
    ("/", 0xBF),
    ("\\", 0xDC),
    (".", 0xBE),
    (",", 0xBC),
    ("Insert", 0x2D),
    ("Home", 0x24),
    ("End", 0x23),
    ("Pause", 0x13),
    ("ScrollLock", 0x91),
];

fn key_code(k: &str) -> Option<u32> {
    if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return (1..=24).contains(&n).then(|| 0x70 + n - 1);
    }
    Some(match k {
        "space" => 0x20,
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "esc" | "escape" => 0x1B,
        "`" | "backtick" | "grave" => 0xC0,
        ";" => 0xBA,
        "/" => 0xBF,
        "\\" => 0xDC,
        "." => 0xBE,
        "," => 0xBC,
        "insert" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pause" => 0x13,
        "scrolllock" => 0x91,
        _ if k.len() == 1 => {
            let c = k.as_bytes()[0].to_ascii_uppercase();
            if c.is_ascii_alphanumeric() {
                c as u32
            } else {
                return None;
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys() {
        assert_eq!(parse_hotkey("F5"), Some((0, 0x74)));
        assert_eq!(parse_hotkey("Alt+Space"), Some((1, 0x20)));
        assert_eq!(parse_hotkey("Ctrl+Shift+K"), Some((6, 0x4B)));
        assert_eq!(parse_hotkey("Ctrl+"), None);
        assert!(is_win_key("Win") && is_win_key(" windows ") && !is_win_key("Win+K"));
    }

    #[test]
    fn hotkey_names_roundtrip() {
        for s in ["Alt+Space", "F4", "Ctrl+Shift+K", "Win+`", "Ctrl+Alt+Home", "Pause"] {
            let (m, v) = parse_hotkey(s).unwrap();
            assert_eq!(hotkey_name(m, v).as_deref(), Some(s));
        }
        assert_eq!(hotkey_name(0, 0x4B), None);
        assert_eq!(hotkey_name(0, 0x20), None);
    }

    #[test]
    fn default_roundtrips() {
        let text = toml::to_string_pretty(&Config::default()).unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back.hotkey, "Alt+Space");
        assert_eq!(back.web.len(), 5);
    }
}
