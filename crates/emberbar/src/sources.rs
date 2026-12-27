//! Everything that produces result rows except the file index: apps, the
//! calculator, system commands, web searches, open windows and path browsing.

use crate::actions::url_encode;
use crate::apps::{App, Applet};
use crate::config::Config;
use crate::{convert, dates};
use crate::items::*;
use crate::items::Setting as S;
use crate::platform::{self, pretty_path};
use emberbar_core::{b64, calc, Results};
use windows::Win32::Foundation::HWND;

pub const G_SEARCH: char = '\u{E721}';
const G_CALC: char = '\u{E8EF}';
const G_CODE: char = '\u{E943}';
const G_GLOBE: char = '\u{E774}';
const G_LOCK: char = '\u{E72E}';
const G_SLEEP: char = '\u{E708}';
const G_RESTART: char = '\u{E777}';
const G_POWER: char = '\u{E7E8}';
const G_SIGNOUT: char = '\u{E748}';
const G_BIN: char = '\u{E74D}';
const G_SETTINGS: char = '\u{E713}';
const G_EDIT: char = '\u{E70F}';
const G_KEYBOARD: char = '\u{E765}';
const G_STARTUP: char = '\u{E768}';
const G_FAST: char = '\u{E945}';
const G_TRAY: char = '\u{E7F4}';
const G_THEME: char = '\u{E706}';
const G_GLASS: char = '\u{E81E}';
const G_SHADOW: char = '\u{E890}';
const G_CORNERS: char = '\u{E739}';
const G_ANIM: char = '\u{E916}';
const G_RECENT: char = '\u{E823}';
const G_GAME: char = '\u{E7FC}';
const G_TIP: char = '\u{E82F}';
const G_CHRISTMAS: char = '\u{E734}';
const G_FILTER: char = '\u{E71C}';
const G_NOTE: char = '\u{E70B}';
const G_CLEAR: char = '\u{E894}';
const G_LIST: char = '\u{E8FD}';
const G_UPDATE: char = '\u{E895}';
const G_COPY: char = '\u{E8C8}';
const G_ABOUT: char = '\u{E946}';
const G_DATE: char = '\u{E787}';
const G_TIMER: char = '\u{E916}';
const G_VOLUME: char = '\u{E767}';
const G_MUTE: char = '\u{E74F}';
const G_PLAY: char = '\u{E768}';
const G_NEXT: char = '\u{E893}';
const G_PREV: char = '\u{E892}';
const G_WIDTH: char = '\u{E740}';
const G_POSITION: char = '\u{E7F4}';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Empty query: recent items.
    Recent,
    Normal,
    /// `>` prefix: switch between open windows.
    Windows,
    /// A path like `C:\Us` or `~\Doc`: browse the filesystem.
    Path,
    /// `?`: tips and filters.
    Help,
    /// EmberBar's own settings page. Not reachable by typing; the app sets it.
    Settings,
}

pub fn mode(q: &str) -> Mode {
    let t = q.trim_start();
    if t.is_empty() {
        Mode::Recent
    } else if t == "?" {
        Mode::Help
    } else if t.starts_with('>') {
        Mode::Windows
    } else if is_path(t) {
        Mode::Path
    } else {
        Mode::Normal
    }
}

fn is_path(t: &str) -> bool {
    let b = t.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b.len() == 2 || b[2] == b'\\' || b[2] == b'/'))
        || t.starts_with("\\\\")
        || t.starts_with("~\\")
        || t.starts_with("~/")
}

pub struct Ctx<'a> {
    pub apps: &'a [App],
    pub applets: &'a [Applet],
    pub cfg: &'a Config,
    pub service: bool,
    /// The service is an older version than this EmberBar's.
    pub indexer_stale: bool,
    /// Running timers: (number, what for, seconds left).
    pub timers: Vec<(u32, String, u64)>,
}

/// Rows that can be computed instantly on the UI thread. Returns whether the
/// file index should also be queried.
pub fn instant(q: &str, ctx: &Ctx, own: HWND) -> (Vec<Item>, bool) {
    let mut out = Vec::new();
    match mode(q) {
        Mode::Recent | Mode::Settings => return (out, false),
        Mode::Help => return (tips(), false),
        Mode::Windows => {
            windows(q.trim_start()[1..].trim(), own, &mut out);
            return (out, false);
        }
        Mode::Path => {
            paths(q.trim(), &mut out);
            return (out, false);
        }
        Mode::Normal => {}
    }
    let q = q.trim();

    // `shortcut insta instagram.com` saves a shortcut; `shortcut` lists them.
    let (first, rest) = q.split_once(' ').unwrap_or((q, ""));
    if first.eq_ignore_ascii_case("shortcut") || first.eq_ignore_ascii_case("alias") {
        shortcut_command(rest.trim(), ctx.cfg, &mut out);
        return (out, false);
    }

    // `timer 10m tea` starts a timer; `timer` lists the running ones.
    let is_timer = first.eq_ignore_ascii_case("timer");
    if is_timer || (first.eq_ignore_ascii_case("remind") && !rest.trim().is_empty()) {
        timer_command(rest.trim(), &ctx.timers, &mut out);
        return (out, false);
    }

    // Shortcuts: the word, or the start of it, puts its target first.
    let ql = q.to_lowercase();
    for sc in &ctx.cfg.shortcuts {
        let k = sc.key.to_lowercase();
        let score = if k == ql {
            20_000
        } else if !ql.contains(' ') && k.starts_with(&ql) {
            9_000 - (k.len() - ql.len()).min(500) as i32
        } else {
            continue;
        };
        let mut it = shortcut_item(sc);
        it.score = score;
        out.push(it);
    }

    // Base64: `b64 text` encodes, `b64d text` decodes.
    if let Some((key, rest)) = q.split_once(' ') {
        let rest = rest.trim();
        let decode = key.eq_ignore_ascii_case("b64d");
        if (decode || key.eq_ignore_ascii_case("b64")) && !rest.is_empty() {
            let it = match decode.then(|| b64::decode_text(rest)) {
                None => {
                    let s = b64::encode(rest.as_bytes());
                    Item::new(&s, "Base64 encoded  ·  Enter to copy", Kind::Base64, Icon::Glyph(G_CODE), Action::Copy(s.clone()))
                }
                Some(Some(s)) => Item::new(&s, "Base64 decoded  ·  Enter to copy", Kind::Base64, Icon::Glyph(G_CODE), Action::Copy(s.clone())),
                Some(None) => Item::new("Not valid Base64 text", rest, Kind::Base64, Icon::Glyph(G_CODE), Action::Insert(q.to_string())),
            };
            out.push(it);
            return (out, false);
        }
    }

    // Quick note: `note call the dentist` appends a line to the notes file.
    if let Some((key, rest)) = q.split_once(' ') {
        let rest = rest.trim();
        if key.eq_ignore_ascii_case("note") && !rest.is_empty() {
            let file = notes_path(ctx.cfg);
            let mut it = Item::new(
                rest,
                format!("Add to {}", platform::file_name(&file)),
                Kind::Note,
                Icon::Glyph(G_NOTE),
                Action::Note(rest.to_string()),
            );
            it.score = 9500;
            out.push(it);
            return (out, false);
        }
    }

    // Web prefix: `g rust lifetimes`.
    if let Some((key, rest)) = q.split_once(' ') {
        if let Some(w) = ctx.cfg.web.iter().find(|w| w.key.eq_ignore_ascii_case(key)) {
            let rest = rest.trim();
            if !rest.is_empty() {
                let mut it = Item::new(
                    format!("Search {} for \u{201C}{rest}\u{201D}", w.name),
                    w.url.replace("{q}", &url_encode(rest)),
                    Kind::Web,
                    Icon::Glyph(G_GLOBE),
                    Action::Url(w.url.replace("{q}", &url_encode(rest))),
                );
                it.score = 9500;
                out.push(it);
                return (out, false);
            }
        }
    }

    if let Some((n, unit)) = convert::units(q) {
        let mut it = Item::new(format!("{n} {unit}"), format!("{q}  \u{b7}  Enter to copy the number"), Kind::Calc, Icon::Glyph(G_CALC), Action::Copy(n));
        it.score = 10_000;
        out.push(it);
    }

    // `days until 25 dec`, `today + 30 days`.
    let (y, m, d) = platform::local_date();
    if let Some(a) = dates::day_number(y, m, d).and_then(|today| dates::answer(q, today)) {
        let mut it = Item::new(a.title, format!("{}  \u{b7}  Enter to copy", a.detail), Kind::Calc, Icon::Glyph(G_DATE), Action::Copy(a.copy));
        it.score = 10_000;
        out.push(it);
    }

    // A website address opens as one.
    if let Some(url) = convert::website(q) {
        let mut it = Item::new(format!("Open {q}"), &url, Kind::Web, Icon::Glyph(G_GLOBE), Action::Url(url.clone())).with_key(format!("u:{}", url.to_lowercase()));
        it.score = 9_000;
        out.push(it);
    }

    if let Some(v) = calc::eval(q) {
        let s = calc::format(v);
        let mut it = Item::new(&s, format!("{q} =  ·  Enter to copy"), Kind::Calc, Icon::Glyph(G_CALC), Action::Copy(s.clone()));
        it.score = 10_000;
        out.push(it);
    }

    let app_item = |app: &crate::apps::App, score: i32, pos: &[usize]| {
        let sub = app.path.as_deref().map(pretty_path).unwrap_or_default();
        let mut it = Item::new(&app.name, sub, Kind::App, Icon::Shell(app.launch_uri()), Action::Open(app.launch_uri()))
            .with_key(format!("a:{}", app.id.to_lowercase()));
        it.score = score;
        it.hl = ranges16(&app.name, pos);
        it.path = app.path.clone();
        it
    };
    let mut found = false;
    for app in ctx.apps {
        if let Some((score, pos)) = fuzzy_words(q, &app.target) {
            found |= score >= 450;
            out.push(app_item(app, score, &pos));
        }
    }
    // Nothing really matched, so it may be misspelt: `ntoepad`. These go below
    // files that do have what was typed in their name.
    if !found {
        out.extend(ctx.apps.iter().filter(|a| typo(q, &a.target)).map(|a| app_item(a, TYPO_SCORE, &[])));
    }

    if q.chars().count() >= 2 {
        commands(q, ctx, &mut out);
    }

    // Always offer a web search as the last resort.
    if let Some(w) = default_web(ctx.cfg) {
        let mut it = Item::new(
            format!("Search {} for \u{201C}{q}\u{201D}", w.name),
            "",
            Kind::Web,
            Icon::Glyph(G_GLOBE),
            Action::Url(w.url.replace("{q}", &url_encode(q))),
        );
        it.score = -100_000;
        out.push(it);
    }
    (out, q.chars().count() >= 2)
}

fn commands(q: &str, ctx: &Ctx, out: &mut Vec<Item>) {
    let sys: &[(&str, &str, char, SysCmd)] = &[
        ("Lock", "lock computer screen", G_LOCK, SysCmd::Lock),
        ("Sleep", "sleep suspend", G_SLEEP, SysCmd::Sleep),
        ("Hibernate", "hibernate", G_SLEEP, SysCmd::Hibernate),
        ("Restart", "restart reboot", G_RESTART, SysCmd::Restart),
        ("Shut down", "shutdown power off turn off", G_POWER, SysCmd::Shutdown),
        ("Sign out", "sign out log off logout", G_SIGNOUT, SysCmd::SignOut),
        ("Empty Recycle Bin", "empty recycle bin trash", G_BIN, SysCmd::EmptyBin),
        ("Windows Settings", "settings control panel", G_SETTINGS, SysCmd::Settings),
        ("Mute or unmute sound", "mute unmute", G_MUTE, SysCmd::Mute),
        ("Volume up", "volume louder", G_VOLUME, SysCmd::VolumeUp),
        ("Volume down", "volume quieter", G_VOLUME, SysCmd::VolumeDown),
        ("Play or pause", "play pause music media", G_PLAY, SysCmd::PlayPause),
        ("Next track", "next skip song", G_NEXT, SysCmd::NextTrack),
        ("Previous track", "previous song", G_PREV, SysCmd::PrevTrack),
    ];
    for &(title, aliases, glyph, cmd) in sys {
        if cmd == SysCmd::Hibernate && !crate::actions::can_hibernate() {
            continue;
        }
        let best = std::iter::once(title)
            .chain(aliases.split(' '))
            .filter_map(|a| fuzzy_words(q, &Target::new(a)).map(|(s, _)| s))
            .max();
        if let Some(score) = best.filter(|s| *s >= 450) {
            let mut it = Item::new(title, "System", Kind::System, Icon::Glyph(glyph), Action::System(cmd))
                .with_key(format!("s:{title}"));
            it.score = score - 40;
            it.confirm = matches!(cmd, SysCmd::Hibernate | SysCmd::Restart | SysCmd::Shutdown | SysCmd::SignOut);
            if let Some((_, pos)) = fuzzy_words(q, &Target::new(title)) {
                it.hl = ranges16(title, &pos);
            }
            out.push(it);
        }
    }

    win_settings(q, out);
    applets(q, ctx.applets, out);

    let mut own: Vec<(&str, &str, Internal)> = vec![
        ("EmberBar: Settings", "emberbar settings preferences hotkey shortcut theme", Internal::Settings),
        ("EmberBar: Open config file", "emberbar config toml edit", Internal::EditConfig),
        ("EmberBar: Rebuild file index", "emberbar rebuild reindex index", Internal::ReloadIndex),
        ("EmberBar: Check for updates", "emberbar update upgrade version", Internal::CheckUpdates),
        ("EmberBar: Import Flow Launcher web searches", "emberbar import flow launcher", Internal::ImportFlow),
        ("EmberBar: Quit", "emberbar quit exit close", Internal::Quit),
    ];
    if ctx.service && ctx.indexer_stale {
        own.insert(0, ("EmberBar: Update the file indexer", "emberbar update indexer service", Internal::InstallIndexer));
    }
    if !ctx.service {
        own.insert(
            0,
            ("EmberBar: Install the fast file indexer", "emberbar install indexer service faster mft", Internal::InstallIndexer),
        );
    }
    for (title, aliases, cmd) in own {
        let best = std::iter::once(title)
            .chain(aliases.split(' '))
            .filter_map(|a| fuzzy_words(q, &Target::new(a)).map(|(s, _)| s))
            .max();
        if let Some(score) = best.filter(|s| *s >= 450) {
            let mut it = Item::new(title, "", Kind::Command, emberbar_icon(), Action::EmberBar(cmd))
                .with_key(format!("h:{title}"));
            it.score = score - 60;
            out.push(it);
        }
    }
}

/// The row at the top of the empty view that offers a new version.
pub fn update_item(version: &str, note: &str) -> Item {
    let title = format!("Update EmberBar to {version}");
    let mut it = Item::new(&title, note, Kind::Command, emberbar_icon(), Action::EmberBar(Internal::Update)).with_key("h:update");
    it.value = "Update".into();
    it
}

/// Rows about EmberBar itself, listed under NEWS above pins and recent items.
pub fn is_news(it: &Item) -> bool {
    matches!(it.key.as_str(), "h:updated" | "h:update" | "h:status" | "h:indexer")
}

/// How a check for updates that was started by hand is going.
pub fn status_item(title: &str, note: &str, checking: bool) -> Item {
    let mut it = Item::new(title, note, Kind::Command, emberbar_icon(), Action::EmberBar(Internal::CheckUpdates)).with_key("h:status");
    it.value = if checking { "\u{2026}" } else { "Check again" }.into();
    it
}

/// The row at the top of the empty view right after an update.
pub fn updated_item() -> Item {
    let v = env!("CARGO_PKG_VERSION");
    let mut it = Item::new(&format!("EmberBar updated to {v}"), "It worked. Enter shows what's new", Kind::Command, emberbar_icon(), Action::Url(crate::update::page(v)))
        .with_key("h:updated");
    it.value = "What's new".into();
    it
}

/// The row at the top of the empty view that offers to update the indexer.
pub fn indexer_item() -> Item {
    let mut it = Item::new(
        "Update the file indexer",
        "A newer one came with the last update. Windows asks for admin once",
        Kind::Command,
        emberbar_icon(),
        Action::EmberBar(Internal::InstallIndexer),
    )
    .with_key("h:indexer");
    it.value = "Update".into();
    it
}

/// EmberBar's own logo, so its commands never look like Windows Settings.
fn emberbar_icon() -> Icon {
    static EXE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    match EXE.get_or_init(|| std::env::current_exe().ok().map(|p| p.to_string_lossy().into_owned())) {
        Some(p) => Icon::Shell(p.clone()),
        None => Icon::Glyph(G_SETTINGS),
    }
}

/// Pages in Windows Settings and a few classic tools: (title, target,
/// keywords, Segoe Fluent glyph). The glyphs are drawn in the same muted
/// colour as every other row icon.
const WIN_SETTINGS: &[(&str, &str, &str, char)] = &[
    ("Display", "ms-settings:display", "screen resolution brightness scale scaling monitor refresh rate hdr", '\u{E7F4}'),
    ("Night light", "ms-settings:nightlight", "blue light night warm", '\u{E708}'),
    ("Sound", "ms-settings:sound", "audio volume speakers headphones microphone output input", '\u{E767}'),
    ("Volume mixer", "ms-settings:apps-volume", "app volume mixer audio", '\u{E767}'),
    ("Notifications", "ms-settings:notifications", "alerts do not disturb focus", '\u{EA8F}'),
    ("Power & battery", "ms-settings:powersleep", "power sleep battery energy saver screen timeout", '\u{E945}'),
    ("Storage", "ms-settings:storagesense", "disk space storage sense cleanup free up", '\u{EDA2}'),
    ("Multitasking", "ms-settings:multitasking", "snap windows alt tab virtual desktops", '\u{E7C4}'),
    ("Clipboard", "ms-settings:clipboard", "clipboard history paste", '\u{E77F}'),
    ("About", "ms-settings:about", "system pc name specs version rename computer device info", '\u{E946}'),
    ("Bluetooth & devices", "ms-settings:bluetooth", "bluetooth devices pair headphones controller", '\u{E702}'),
    ("Printers & scanners", "ms-settings:printers", "printer scanner print", '\u{E749}'),
    ("Mouse", "ms-settings:mousetouchpad", "mouse pointer cursor speed scroll", '\u{E962}'),
    ("Touchpad", "ms-settings:devices-touchpad", "touchpad trackpad gestures", '\u{E962}'),
    ("Wi-Fi", "ms-settings:network-wifi", "wifi wireless network internet", '\u{E701}'),
    ("Network & internet", "ms-settings:network", "network internet ethernet ip dns adapter", '\u{E839}'),
    ("VPN", "ms-settings:network-vpn", "vpn", '\u{E705}'),
    ("Proxy", "ms-settings:network-proxy", "proxy", '\u{E774}'),
    ("Airplane mode", "ms-settings:network-airplanemode", "airplane flight mode", '\u{E709}'),
    ("Mobile hotspot", "ms-settings:network-mobilehotspot", "hotspot tethering share internet", '\u{E88A}'),
    ("Personalization", "ms-settings:personalization", "personalize appearance", '\u{E771}'),
    ("Background", "ms-settings:personalization-background", "wallpaper desktop background", '\u{E91B}'),
    ("Colors", "ms-settings:colors", "dark mode light mode theme accent colour color transparency", '\u{E790}'),
    ("Themes", "ms-settings:themes", "theme cursor icons", '\u{E771}'),
    ("Lock screen", "ms-settings:lockscreen", "lock screen", '\u{E72E}'),
    ("Start menu", "ms-settings:personalization-start", "start menu pins recommended", '\u{ECA5}'),
    ("Taskbar", "ms-settings:taskbar", "taskbar system tray icons", '\u{E7C4}'),
    ("Fonts", "ms-settings:fonts", "fonts typeface", '\u{E8D2}'),
    ("Installed apps", "ms-settings:appsfeatures", "uninstall apps programs remove features", '\u{E71D}'),
    ("Default apps", "ms-settings:defaultapps", "default browser apps file associations open with", '\u{E7AC}'),
    ("Startup apps", "ms-settings:startupapps", "startup boot autostart login", '\u{E768}'),
    ("Optional features", "ms-settings:optionalfeatures", "optional features add", '\u{E710}'),
    ("Your info", "ms-settings:yourinfo", "account profile picture microsoft account", '\u{E77B}'),
    ("Sign-in options", "ms-settings:signinoptions", "password pin windows hello fingerprint face login", '\u{E8D7}'),
    ("Email & accounts", "ms-settings:emailandaccounts", "email accounts work school", '\u{E715}'),
    ("Date & time", "ms-settings:dateandtime", "date time clock timezone time zone", '\u{E823}'),
    ("Language & region", "ms-settings:regionlanguage", "language region locale keyboard layout", '\u{E8C1}'),
    ("Typing", "ms-settings:typing", "keyboard typing autocorrect spellcheck", '\u{E765}'),
    ("Speech", "ms-settings:speech", "voice speech dictation", '\u{E720}'),
    ("Game Bar", "ms-settings:gaming-gamebar", "game bar xbox gaming record", '\u{E7FC}'),
    ("Game Mode", "ms-settings:gaming-gamemode", "game mode gaming performance", '\u{E7FC}'),
    ("Graphics", "ms-settings:display-advancedgraphics", "gpu graphics preference performance", '\u{E9D9}'),
    ("Accessibility", "ms-settings:easeofaccess", "accessibility ease of access", '\u{E776}'),
    ("Text size", "ms-settings:easeofaccess-display", "text size larger bigger", '\u{E8D2}'),
    ("Magnifier", "ms-settings:easeofaccess-magnifier", "magnifier zoom", '\u{E71E}'),
    ("Narrator", "ms-settings:easeofaccess-narrator", "narrator screen reader", '\u{E776}'),
    ("Privacy & security", "ms-settings:privacy", "privacy security permissions", '\u{EA18}'),
    ("Camera permissions", "ms-settings:privacy-webcam", "camera webcam privacy", '\u{E722}'),
    ("Microphone permissions", "ms-settings:privacy-microphone", "microphone mic privacy", '\u{E720}'),
    ("Location", "ms-settings:privacy-location", "location gps privacy", '\u{E707}'),
    ("Windows Security", "windowsdefender:", "antivirus defender virus firewall security", '\u{EA18}'),
    ("Windows Update", "ms-settings:windowsupdate", "update updates patch upgrade", '\u{E895}'),
    ("Recovery", "ms-settings:recovery", "reset recovery restore reinstall", '\u{E777}'),
    ("Activation", "ms-settings:activation", "activation product key license", '\u{E73E}'),
    ("For developers", "ms-settings:developers", "developer mode sudo", '\u{E943}'),
    ("Control Panel", "control.exe", "control panel classic", '\u{E713}'),
    ("Device Manager", "devmgmt.msc", "device manager drivers hardware", '\u{E772}'),
    ("Environment variables", "SystemPropertiesAdvanced.exe", "environment variables path advanced system settings", '\u{E943}'),
    ("Disk Management", "diskmgmt.msc", "disk management partition format drive", '\u{EDA2}'),
    ("Services", "services.msc", "services", '\u{E90F}'),
];

/// Windows settings pages: a title match at substring strength, or a keyword
/// match at word-prefix strength, so `re` doesn't flood the list.
fn win_settings(q: &str, out: &mut Vec<Item>) {
    // Two letters match half the titles somewhere and most keywords at a word
    // start, so short queries only look at word starts in titles.
    let short = q.chars().count() < 3;
    let floor = if short { 600 } else { 450 };
    for &(title, target, keywords, glyph) in WIN_SETTINGS {
        let t = fuzzy_words(q, &Target::new(title)).filter(|(s, _)| *s >= floor);
        // Every query word has to start one of the keywords: `dark mode`
        // finds Colors through "dark" and "mode" separately.
        let k = if short {
            None
        } else {
            let kw: Vec<Target> = keywords.split(' ').map(Target::new).collect();
            q.split_whitespace()
                .map(|w| kw.iter().filter_map(|t| fuzzy_words(w, t).map(|(s, _)| s)).max().filter(|s| *s >= 650))
                .collect::<Option<Vec<i32>>>()
                .filter(|v| !v.is_empty())
                .map(|v| v.iter().sum::<i32>() / v.len() as i32)
        };
        let score = match (&t, k) {
            (Some((a, _)), Some(b)) => (*a).max(b),
            (Some((a, _)), None) => *a,
            (None, Some(b)) => b - 30,
            (None, None) => continue,
        };
        let sub = if target.contains(':') { "Windows Settings" } else { "Windows tool" };
        let mut it = Item::new(title, sub, Kind::WinSetting, Icon::Glyph(glyph), Action::Open(target.to_string()))
            .with_key(format!("w:{target}"));
        it.score = score - 50;
        if let Some((_, pos)) = t {
            it.hl = ranges16(title, &pos);
        }
        out.push(it);
    }
}

/// Control Panel applets, matched on their title the same way as settings
/// pages, and ranked just below a settings page with the same name.
fn applets(q: &str, applets: &[Applet], out: &mut Vec<Item>) {
    let floor = if q.chars().count() < 3 { 600 } else { 450 };
    for a in applets {
        // Already listed as a Windows tool, e.g. Device Manager.
        if WIN_SETTINGS.iter().any(|(t, target, ..)| !target.contains(':') && t.eq_ignore_ascii_case(&a.name)) {
            continue;
        }
        let Some((score, pos)) = fuzzy_words(q, &a.target).filter(|(s, _)| *s >= floor) else { continue };
        let mut it = Item::new(&a.name, "Control Panel", Kind::WinSetting, Icon::Shell(a.uri.clone()), Action::Open(a.uri.clone()))
            .with_key(format!("cp:{}", a.uri.to_lowercase()));
        it.score = score - 55;
        it.hl = ranges16(&a.name, &pos);
        out.push(it);
    }
}

/// Where `note ...` writes: the configured file, or Documents\EmberBar notes.md.
pub fn notes_path(cfg: &Config) -> String {
    if !cfg.notes.trim().is_empty() {
        return expand_home(cfg.notes.trim());
    }
    let docs = std::env::var_os("USERPROFILE").map(|h| format!("{}\\Documents", h.to_string_lossy())).unwrap_or_default();
    // Notes started in Heimdall carry on in the same file.
    let old = format!("{docs}\\Heimdall notes.md");
    let new = format!("{docs}\\EmberBar notes.md");
    if !std::path::Path::new(&new).exists() && std::path::Path::new(&old).exists() { old } else { new }
}

/// Append `text` to the notes file as a timestamped Markdown list item.
pub fn save_note(cfg: &Config, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let path = notes_path(cfg);
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
    // Start on a fresh line if the file doesn't end with one.
    let len = f.metadata()?.len();
    let lead = if len > 0 && !ends_with_newline(&path) { "\n" } else { "" };
    writeln!(f, "{lead}- {} {text}", platform::local_timestamp())
}

fn ends_with_newline(path: &str) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let mut last = [0u8; 1];
    std::fs::File::open(path)
        .and_then(|mut f| {
            f.seek(SeekFrom::End(-1))?;
            f.read_exact(&mut last)
        })
        .map(|_| last[0] == b'\n')
        .unwrap_or(true)
}

/// The `?` page: what you can type.
fn tips() -> Vec<Item> {
    let rows: &[(&str, &str, char, &str)] = &[
        ("ext:pdf", "Only these extensions, e.g. ext:pdf,docx", G_FILTER, "ext:"),
        ("type:image", "Also video, audio, doc, code, archive, app, folder and file", G_FILTER, "type:"),
        ("in:downloads", "Inside a folder with this name", G_FILTER, "in:"),
        ("-in:node_modules", "Leave out a folder or drive", G_FILTER, "-in:"),
        ("size:>100mb", "Bigger than a size; size:<1mb for smaller", G_FILTER, "size:>"),
        ("mod:week", "Changed recently: today, week, month, 3d, 12h", G_FILTER, "mod:"),
        (">", "Switch between open windows", G_TIP, ">"),
        ("C:\\", "Browse folders by path; Tab completes a folder", G_TIP, "C:\\"),
        ("g rust lifetimes", "Search the web with a prefix: g, ddg, yt, gh, wiki", G_GLOBE, "g "),
        ("2 * (3 + 4)", "Calculator; Enter copies the answer", G_CALC, ""),
        ("b64 hello", "Base64 encode; b64d decodes. Enter copies it", G_CODE, "b64 "),
        ("github.com", "Open a website by its address", G_GLOBE, ""),
        ("10 km to mi", "Convert length, weight, volume, speed, data, time and temperature", G_CALC, ""),
        ("timer 10m tea", "Get a notification when the time is up; timer lists the running ones", G_TIMER, "timer "),
        ("days until 25 dec", "Also today + 30 days, 3 weeks ago, what day is 14 march", G_DATE, "days until "),
        ("volume, mute, next track", "Control sound and music", G_VOLUME, ""),
        ("note buy milk", "Add a line to your notes file (notes in the config)", G_NOTE, "note "),
        ("shortcut insta instagram.com", "Make a word open a site, file, folder or app; shortcut lists them", G_TIP, "shortcut "),
    ];
    let mut out: Vec<Item> = rows
        .iter()
        .map(|&(title, sub, glyph, insert)| {
            Item::new(title, sub, Kind::Tip, Icon::Glyph(glyph), Action::Insert(insert.to_string())).with_key(format!("tip:{title}"))
        })
        .collect();
    out.push(
        Item::new("EmberBar settings", "Change the hotkey, theme, shadow and more", Kind::Tip, emberbar_icon(), Action::EmberBar(Internal::Settings))
            .with_key("tip:settings"),
    );
    let n = out.len() as i32;
    for (i, it) in out.iter_mut().enumerate() {
        it.score = n - i as i32;
    }
    out
}

/// Above files that only match by scattered letters, below real matches.
const TYPO_SCORE: i32 = 150;

/// The settings page's tabs.
pub const TABS: [&str; 5] = ["General", "Look", "Search", "Shortcuts", "More"];

/// EmberBar's settings page: one tab, or with something typed, what matches it
/// in any of them. `recording` and `notice` describe the hotkey row while a new
/// shortcut is being captured.
pub fn settings(q: &str, tab: usize, cfg: &Config, recording: bool, notice: Option<&str>, has_recent: bool, update_note: &str) -> Vec<Item> {
    let on = |b: bool| if b { "On" } else { "Off" }.to_string();
    let cap = |s: &str| {
        let mut c = s.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
    };
    let hotkey_sub = match (recording, notice) {
        (true, _) => "Press the new shortcut now. Esc cancels.",
        (false, Some(n)) => n,
        (false, None) => "Opens EmberBar. The default is Alt+Space. Win alone or Ctrl twice also work",
    };
    let hotkey = if recording { "\u{2026}".to_string() } else { cfg.hotkey.clone() };
    let web = default_web(cfg).map(|w| w.name.clone()).unwrap_or_default();
    let set = |s: Setting| Action::EmberBar(Internal::Set(s));
    let run = Action::EmberBar;
    let next = "Used the next time you open EmberBar";
    // (tab, title, subtitle, glyph, action, value)
    let mut rows: Vec<(usize, &str, &str, char, Action, String)> = vec![
        (0, "Hotkey", hotkey_sub, G_KEYBOARD, set(S::Hotkey), hotkey),
        (0, "Start with Windows", "Open in the background when you sign in", G_STARTUP, set(S::Autostart), on(cfg.start_with_windows)),
        (0, "Start up faster", "Use Task Scheduler to skip the wait Windows gives startup apps", G_FAST, set(S::FastStart), on(cfg.start_with_windows && cfg.fast_start)),
        (0, "Tray icon", "Show EmberBar in the notification area", G_TRAY, set(S::Tray), on(cfg.tray)),
        (0, "Game mode", "Release the hotkey while a fullscreen game has focus", G_GAME, set(S::GameMode), on(cfg.game_mode)),
        (0, "Updates", update_note, G_UPDATE, set(S::Updates), cap(&cfg.updates)),
        (1, "Theme", "System, dark or light", G_THEME, set(S::Theme), cap(&cfg.theme)),
        (1, "Glass", "Liquid, auto (follow Windows transparency) or solid", G_GLASS, set(S::Glass), cap(&cfg.glass)),
        (1, "Shadow", "Normal, soft or off", G_SHADOW, set(S::Shadow), cap(&cfg.shadow)),
        (1, "Corners", "Round, Windows (like Windows 11) or square", G_CORNERS, set(S::Corners), cap(&cfg.corners)),
        (1, "Window width", next, G_WIDTH, set(S::Width), format!("{:.0}", cfg.width)),
        (1, "Window position", next, G_POSITION, set(S::Position), cap(&cfg.position)),
        (1, "Animations", "Turn off to make everything appear instantly", G_ANIM, set(S::Animations), on(cfg.animations)),
        (1, "Christmas mode", "Snow falls in the search window until you turn it off", G_CHRISTMAS, set(S::Christmas), on(cfg.christmas)),
        (2, "Web search", "The search engine offered under every search", G_GLOBE, set(S::WebSearch), web),
        (2, "Search results shown", "Listed at once while searching; scroll for more", G_LIST, set(S::SearchRows), cfg.max_results.clamp(11, 14).to_string()),
        (2, "Recent items", "Show recent files when the search box is empty", G_RECENT, set(S::Recent), on(cfg.show_recent)),
        (2, "Recent items shown", "Pinned and recent items listed before you type", G_RECENT, set(S::RecentRows), cfg.max_recent.clamp(3, 14).to_string()),
        (2, "Clear search on close", "Open with an empty search box every time", G_CLEAR, set(S::ClearOnClose), on(cfg.clear_on_close)),
        (2, "Close after copying a path", "Ctrl+C or Copy path closes EmberBar so you can paste right away", G_COPY, set(S::CloseOnCopy), on(cfg.close_on_copy)),
        (2, "Clear recent items", "Forget recently opened files and folders. Pinned items stay", G_BIN, run(Internal::ClearRecent), if has_recent { "Clear" } else { "Empty" }.into()),
        (3, "Add a shortcut", "Make a word open a site, file, folder or app, like insta for Instagram", G_TIP, Action::Insert("shortcut ".into()), "Add".into()),
    ];
    let opens: Vec<String> = cfg.shortcuts.iter().map(|s| format!("Opens {}", s.target)).collect();
    for (sc, sub) in cfg.shortcuts.iter().zip(&opens) {
        rows.push((3, &sc.key, sub, G_GLOBE, Action::Insert(format!("shortcut {}", sc.key)), "Change".into()));
    }
    rows.extend([
        (4, "Tips", "Everything you can type, with examples", G_TIP, Action::Insert("?".into()), "Show".into()),
        (4, "Check for updates", "Look for a newer version now", G_UPDATE, run(Internal::CheckUpdates), "Check".into()),
        (4, "Open config file", "Excluded folders, web searches, accent colour and more", G_EDIT, run(Internal::EditConfig), "Open".into()),
        (4, "Rebuild file index", "If files are missing from the results", G_SEARCH, run(Internal::ReloadIndex), "Rebuild".into()),
        (4, "Import from Flow Launcher", "Bring over its web searches", G_GLOBE, run(Internal::ImportFlow), "Import".into()),
        (4, "About EmberBar", concat!("Version ", env!("CARGO_PKG_VERSION"), " by denisxd7"), G_ABOUT, Action::Url("https://github.com/denisxd7/EmberBar".into()), "Open".into()),
    ]);
    let q = q.trim();
    let mut out = Vec::new();
    for (t, title, sub, glyph, action, value) in rows {
        let mut pos = Vec::new();
        if q.is_empty() {
            if t != tab {
                continue;
            }
        } else if let Some((_, p)) = fuzzy_words(q, &Target::new(title)) {
            pos = p;
        } else if fuzzy_words(q, &Target::new(sub)).is_none_or(|(s, _)| s < 600) {
            // In the description only whole words or their starts count.
            continue;
        }
        let key = if t == 3 { format!("set:word:{title}") } else { format!("set:{title}") };
        let mut it = Item::new(title, sub, Kind::Setting, Icon::Glyph(glyph), action).with_key(key);
        it.hl = ranges16(title, &pos);
        it.value = value;
        out.push(it);
    }
    let n = out.len() as i32;
    for (i, it) in out.iter_mut().enumerate() {
        it.score = 1000 + n - i as i32;
    }
    out
}

/// `timer`, `timer 10m` and `timer 10m tea`.
fn timer_command(args: &str, running: &[(u32, String, u64)], out: &mut Vec<Item>) {
    let mut first = match convert::duration(args) {
        Some((secs, label)) => Item::new(
            format!("Start a {} timer", convert::span(secs)),
            if label.is_empty() { "You'll get a notification when it's done".into() } else { format!("Then remind you: {label}") },
            Kind::Command,
            Icon::Glyph(G_TIMER),
            Action::Timer(secs, label),
        ),
        None => Item::new(
            "Set a timer",
            "Type a time, up to 24 hours, and what it's for: timer 10m tea, timer 1h30m",
            Kind::Command,
            Icon::Glyph(G_TIMER),
            Action::Insert("timer ".into()),
        ),
    };
    first.score = 1_000_000;
    out.push(first);
    for (i, (id, label, left)) in running.iter().enumerate() {
        let title = if label.is_empty() { "Timer" } else { label };
        let mut it = Item::new(title, format!("{} left  \u{b7}  Enter cancels it", convert::span(*left)), Kind::Command, Icon::Glyph(G_TIMER), Action::CancelTimer(*id))
            .with_key(format!("timer:{id}"));
        it.score = 1000 - i as i32;
        out.push(it);
    }
}

fn windows(filter: &str, own: HWND, out: &mut Vec<Item>) {
    for (i, w) in platform::windows(own).into_iter().enumerate() {
        let exe = w.exe.as_deref().map(platform::file_name).unwrap_or("").to_string();
        let target = Target::new(&format!("{} {}", w.title, exe.trim_end_matches(".exe")));
        let score = if filter.is_empty() {
            Some(1000 - i as i32)
        } else {
            fuzzy_words(filter, &target).map(|(s, _)| s)
        };
        let Some(score) = score else { continue };
        let icon = w.exe.clone().map(Icon::Shell).unwrap_or(Icon::None);
        let mut it = Item::new(&w.title, &exe, Kind::Window, icon, Action::Window(w.hwnd));
        it.score = score;
        if !filter.is_empty() {
            it.hl = highlight_tokens(&w.title, filter);
        }
        out.push(it);
    }
}

fn expand_home(t: &str) -> String {
    if let Some(rest) = t.strip_prefix("~\\").or_else(|| t.strip_prefix("~/")) {
        if let Some(home) = std::env::var_os("USERPROFILE") {
            return format!("{}\\{}", home.to_string_lossy(), rest);
        }
    }
    t.replace('/', "\\")
}

/// Browse: `C:\Users\et` lists entries of `C:\Users\` starting with `et`.
fn paths(q: &str, out: &mut Vec<Item>) {
    let full = expand_home(q);
    let (dir, partial) = match full.rfind('\\') {
        Some(i) => (&full[..=i], &full[i + 1..]),
        None => (full.as_str(), ""),
    };
    let dir = if dir.len() == 2 { format!("{dir}\\") } else { dir.to_string() };
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    let pl = partial.to_lowercase();
    let mut rows: Vec<(i32, bool, String)> = rd
        .flatten()
        .take(5000)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let nl = name.to_lowercase();
            let score = if pl.is_empty() {
                0
            } else if nl.starts_with(&pl) {
                100
            } else if nl.contains(&pl) {
                40
            } else {
                return None;
            };
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            Some((score + if is_dir { 10 } else { 0 }, is_dir, name))
        })
        .collect();
    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.2.to_lowercase().cmp(&b.2.to_lowercase())));
    for (i, (score, is_dir, name)) in rows.into_iter().take(60).enumerate() {
        let path = format!("{dir}{name}");
        let mut it = Item::new(
            &name,
            pretty_path(&dir),
            if is_dir { Kind::Folder } else { Kind::File },
            Icon::Shell(path.clone()),
            Action::Open(path.clone()),
        )
        .with_key(format!("f:{}", path.to_lowercase()));
        it.score = score * 10 - i as i32;
        it.hl = highlight_tokens(&name, partial);
        it.path = Some(path);
        out.push(it);
    }
}

pub fn file_items(r: &Results, query: &str) -> Vec<Item> {
    r.hits
        .iter()
        .map(|h| {
            let name = platform::file_name(&h.path).to_string();
            let mut it = Item::new(
                &name,
                pretty_path(platform::parent_dir(&h.path)),
                if h.dir { Kind::Folder } else { Kind::File },
                Icon::Shell(h.path.clone()),
                Action::Open(h.path.clone()),
            )
            .with_key(format!("f:{}", h.path.to_lowercase()));
            // Index scores sit roughly in -150..250; place them below strong app
            // matches but above weak ones.
            it.score = 120 + h.score;
            it.hl = highlight_tokens(&name, query);
            it.path = Some(h.path.clone());
            it
        })
        .collect()
}

/// Rows for recent documents (Windows' own Recent list).
pub fn recent_items(paths: &[String]) -> Vec<Item> {
    paths
        .iter()
        .map(|p| {
            let dir = std::path::Path::new(p).is_dir();
            let mut it = Item::new(
                platform::file_name(p),
                pretty_path(platform::parent_dir(p)),
                if dir { Kind::Folder } else { Kind::File },
                Icon::Shell(p.clone()),
                Action::Open(p.clone()),
            )
            .with_key(format!("f:{}", p.to_lowercase()));
            it.path = Some(p.clone());
            it
        })
        .collect()
}

/// Tab completion target for a row: folders become the new query.
pub fn completion(it: &Item) -> Option<String> {
    let p = it.path.as_ref()?;
    Some(if it.kind == Kind::Folder { format!("{}\\", p.trim_end_matches('\\')) } else { p.clone() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(q: &str) -> Vec<String> {
        let mut out = Vec::new();
        win_settings(q, &mut out);
        out.into_iter().map(|i| i.title).collect()
    }

    #[test]
    fn windows_settings_search() {
        assert!(titles("dark mode").contains(&"Colors".to_string()));
        assert!(titles("bluetooth").contains(&"Bluetooth & devices".to_string()));
        assert!(titles("uninstall").contains(&"Installed apps".to_string()));
        assert!(titles("display").contains(&"Display".to_string()));
        assert!(titles("wallpaper").contains(&"Background".to_string()));
        let re = titles("re");
        assert!(re.len() < 6, "{re:?}");
    }

    #[test]
    fn notes_append_lines() {
        let path = std::env::temp_dir().join(format!("emberbar-notes-{}.md", std::process::id()));
        std::fs::write(&path, "# Inbox").unwrap();
        let cfg = Config { notes: path.to_string_lossy().into_owned(), ..Config::default() };
        save_note(&cfg, "first").unwrap();
        save_note(&cfg, "second").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).ok();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text:?}");
        assert!(lines[1].starts_with("- 20") && lines[1].ends_with(" first"));
        assert!(lines[2].ends_with(" second") && text.ends_with('\n'));
    }

    #[test]
    fn typed_answers() {
        let cfg = Config::default();
        let ctx = Ctx { apps: &[], applets: &[], cfg: &cfg, service: false, indexer_stale: false, timers: vec![(7, "tea".into(), 90)] };
        let top = |q: &str| {
            let mut rows = instant(q, &ctx, HWND::default()).0;
            rows.sort_by_key(|i| -i.score);
            rows
        };
        assert!(matches!(&top("github.com")[0].action, Action::Url(u) if u == "https://github.com"));
        assert!(matches!(&top("10 km to mi")[0].action, Action::Copy(n) if n == "6.2137"));
        assert!(matches!(&top("timer 5m eggs")[0].action, Action::Timer(300, l) if l == "eggs"));
        assert!(matches!(top("timer")[1].action, Action::CancelTimer(7)));
        assert!(matches!(top("mute")[0].action, Action::System(SysCmd::Mute)));
        // A file name isn't a website.
        assert!(!top("main.rs").iter().any(|i| i.key.starts_with("u:")));
    }

    #[test]
    fn settings_tabs_and_filter() {
        let cfg = Config::default();
        let page = |q: &str, tab| settings(q, tab, &cfg, false, None, true, "");
        // Every tab has something and fits without scrolling.
        for tab in 0..TABS.len() {
            assert!((1..=10).contains(&page("", tab).len()), "{tab}");
        }
        // Typing looks through all of them, descriptions too.
        assert_eq!(page("christmas", 0)[0].title, "Christmas mode");
        assert!(page("dark", 0).iter().any(|i| i.title == "Theme"));
        assert!(page("zzzz", 0).is_empty());
        let mut keys: Vec<String> = (0..TABS.len()).flat_map(|t| page("", t)).map(|i| i.key).collect();
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n);
    }

    #[test]
    fn note_prefix() {
        let cfg = Config::default();
        let ctx = Ctx { apps: &[], applets: &[], cfg: &cfg, service: false, indexer_stale: false, timers: Vec::new() };
        let (rows, files) = instant("note call the dentist", &ctx, HWND::default());
        assert!(!files);
        assert!(matches!(&rows[0].action, Action::Note(t) if t == "call the dentist"));
    }
}

/// The web search offered under every search: `default_web`, else the first.
pub fn default_web(cfg: &Config) -> Option<&crate::config::WebSearch> {
    cfg.web.iter().find(|w| w.key.eq_ignore_ascii_case(&cfg.default_web)).or_else(|| cfg.web.first())
}

/// A shortcut's target as a web address, when it is one. `instagram.com`
/// becomes `https://instagram.com`; paths stay paths.
pub fn shortcut_url(t: &str) -> Option<String> {
    let t = t.trim();
    let lower = t.to_ascii_lowercase();
    if lower.contains("://") || lower.starts_with("mailto:") {
        return Some(t.to_string());
    }
    let looks_like_host = t.contains('.') && !t.contains('\\') && !t.contains(' ') && !t.starts_with('.');
    if looks_like_host && !is_path(t) && !std::path::Path::new(t).exists() {
        return Some(format!("https://{t}"));
    }
    None
}

/// The row for a shortcut: a link, or a file, folder or app with all their actions.
pub fn shortcut_item(sc: &crate::config::Shortcut) -> Item {
    let key = format!("s:{}", sc.key.to_lowercase());
    let target = sc.target.trim().trim_matches('"');
    if let Some(url) = shortcut_url(target) {
        let shown = url.split_once("://").map_or(url.as_str(), |(_, r)| r).trim_end_matches('/');
        let title = format!("Open {shown}");
        return Item::new(title, format!("Shortcut \u{201C}{}\u{201D}  \u{00B7}  {url}", sc.key), Kind::Web, Icon::Glyph(G_GLOBE), Action::Url(url.clone()))
            .with_key(key);
    }
    let path = target.to_string();
    let lower = path.to_ascii_lowercase();
    let kind = if std::path::Path::new(&path).is_dir() {
        Kind::Folder
    } else if [".exe", ".lnk", ".appref-ms", ".bat", ".cmd"].iter().any(|e| lower.ends_with(e)) {
        Kind::App
    } else {
        Kind::File
    };
    let name = platform::file_name(&path);
    let title = format!("Open {}", if name.is_empty() { path.as_str() } else { name });
    let mut it = Item::new(title, format!("Shortcut \u{201C}{}\u{201D}  \u{00B7}  {}", sc.key, pretty_path(&path)), kind, Icon::Shell(path.clone()), Action::Open(path.clone()))
        .with_key(key);
    it.path = Some(path);
    it
}

/// `shortcut`, `shortcut insta` and `shortcut insta instagram.com`.
fn shortcut_command(args: &str, cfg: &Config, out: &mut Vec<Item>) {
    let (key, target) = args.split_once(' ').map(|(k, t)| (k.trim(), t.trim())).unwrap_or((args, ""));
    let existing = cfg.shortcuts.iter().find(|s| s.key.eq_ignore_ascii_case(key));
    if key.is_empty() {
        let mut hint = Item::new(
            "Add a shortcut",
            "Type shortcut, a word, then a site or a path: shortcut insta instagram.com",
            Kind::Command,
            Icon::Glyph(G_TIP),
            Action::Insert("shortcut ".into()),
        );
        hint.score = 1_000_000;
        out.push(hint);
        for (i, sc) in cfg.shortcuts.iter().enumerate() {
            let mut it = shortcut_item(sc);
            it.score = 1000 - i as i32;
            out.push(it);
        }
        return;
    }
    if target.is_empty() {
        let mut it = match existing {
            Some(sc) => {
                let mut it = shortcut_item(sc);
                it.score = 2;
                out.push(it);
                Item::new(
                    format!("Remove shortcut \u{201C}{}\u{201D}", sc.key),
                    format!("Or type what it should open instead after {}", sc.key),
                    Kind::Command,
                    Icon::Glyph(G_TIP),
                    Action::RemoveShortcut(sc.key.clone()),
                )
            }
            None => Item::new(
                format!("What should \u{201C}{key}\u{201D} open?"),
                "Type a site (instagram.com) or a file, folder or app path after it",
                Kind::Command,
                Icon::Glyph(G_TIP),
                Action::Insert(format!("shortcut {key} ")),
            ),
        };
        it.score = 1;
        out.push(it);
        return;
    }
    let target = target.trim_matches('"');
    let what = shortcut_url(target).unwrap_or_else(|| target.to_string());
    let verb = if existing.is_some() { "Change" } else { "Add" };
    let mut it = Item::new(
        format!("{verb} shortcut \u{201C}{key}\u{201D}"),
        format!("Typing {key} will open {what}"),
        Kind::Command,
        Icon::Glyph(G_TIP),
        Action::AddShortcut(key.to_string(), target.to_string()),
    );
    it.score = 1;
    out.push(it);
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;
    use crate::config::Shortcut;

    fn sc(key: &str, target: &str) -> Shortcut {
        Shortcut { key: key.into(), target: target.into() }
    }

    #[test]
    fn urls_and_paths() {
        assert_eq!(shortcut_url("instagram.com").as_deref(), Some("https://instagram.com"));
        assert_eq!(shortcut_url("https://x.com/a b").as_deref(), Some("https://x.com/a b"));
        assert_eq!(shortcut_url("www.google.com").as_deref(), Some("https://www.google.com"));
        assert_eq!(shortcut_url(r"C:\Users\me\notes.txt"), None);
        assert_eq!(shortcut_url(r"D:\Games"), None);
    }

    #[test]
    fn items() {
        let it = shortcut_item(&sc("insta", "instagram.com"));
        assert_eq!(it.title, "Open instagram.com");
        assert!(matches!(it.action, Action::Url(ref u) if u == "https://instagram.com"));
        assert_eq!(it.key, "s:insta");
        let it = shortcut_item(&sc("np", r"C:\Windows\notepad.exe"));
        assert_eq!(it.kind, Kind::App);
        assert_eq!(it.path.as_deref(), Some(r"C:\Windows\notepad.exe"));
    }

    #[test]
    fn command_rows() {
        let cfg = Config { shortcuts: vec![sc("insta", "instagram.com")], ..Config::default() };
        let mut out = Vec::new();
        shortcut_command("gh github.com", &cfg, &mut out);
        assert!(matches!(out[0].action, Action::AddShortcut(ref k, ref t) if k == "gh" && t == "github.com"));
        out.clear();
        shortcut_command("insta", &cfg, &mut out);
        assert!(out.iter().any(|i| matches!(i.action, Action::RemoveShortcut(ref k) if k == "insta")));
        out.clear();
        shortcut_command("", &cfg, &mut out);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn config_round_trip() {
        let cfg = Config { shortcuts: vec![sc("insta", "https://instagram.com")], ..Config::default() };
        let text = toml::to_string(&cfg).unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back.shortcuts.len(), 1);
        assert_eq!(back.shortcuts[0].key, "insta");
        // An older config without the new keys still loads, with DuckDuckGo.
        let old: Config = toml::from_str("hotkey = \"Ctrl+Space\"").unwrap();
        assert!(old.shortcuts.is_empty());
        // Christmas mode is off until asked for, then survives a save.
        assert!(!old.christmas);
        let on = toml::to_string(&Config { christmas: true, ..Config::default() }).unwrap();
        assert!(toml::from_str::<Config>(&on).unwrap().christmas);
        assert_eq!(old.default_web, "ddg");
    }
}
