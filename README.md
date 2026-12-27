<p align="center">
  <img src="docs/logo.svg" width="112" alt="EmberBar logo">
</p>

<h1 align="center">EmberBar</h1>

<p align="center">
  A fast search bar and launcher for Windows, written in Rust.<br>
  <a href="https://github.com/denisxd7/EmberBar/releases/latest">Download</a> · <a href="https://github.com/denisxd7/EmberBar/releases">Changelog</a>
</p>

<p align="center">
  <img src="docs/search.png" width="760" alt="EmberBar showing an app, with its details and actions beside the results">
</p>

Press <kbd>Alt</kbd> + <kbd>Space</kbd>, the default key, and type. EmberBar finds your apps, your files on every drive, Windows settings and open windows, and shows what you can do with each one next to the results. It's a small native app, with no Electron or .NET.

## How it looks

| | |
|:---:|:---:|
| <img src="docs/light.png" alt="The light theme, with the wallpaper's colours showing through the glass"><br>Light theme | <img src="docs/christmas.png" alt="Snow falling in the search window"><br>Christmas mode |
| <img src="docs/shortcut.png" alt="Typing insta offers to open instagram.com"><br>Your own shortcuts | <img src="docs/convert.png" alt="Typing 10 km to mi shows 6.2137 mi"><br>Unit conversion |
| <img src="docs/timer.png" alt="Typing timer 10m tea offers to start a 10 minute timer"><br>Timers | <img src="docs/settings.png" alt="The Look tab in the settings"><br>Settings |

## Install

Download `EmberBar-x.y.z-x64-setup.exe` from the [latest release](https://github.com/denisxd7/EmberBar/releases/latest) and run it. It needs 64-bit Windows 10 or 11.

- Windows asks for admin once, for the service that makes file search faster. You can untick it, and EmberBar then indexes your files itself.
- If you have Heimdall, the setup offers to remove it. EmberBar starts with your Heimdall settings, shortcuts and history, so it keeps your old hotkey if you had changed it.
- The app isn't code-signed, so Windows SmartScreen or your antivirus may warn about it. The source is all here if you would rather build it yourself.

To remove it, use Settings > Apps like any other program.

## What it does

**Details beside the results.** Select an app or file to see its version, size, publisher and dates, with buttons to open it, run it as admin, show it in Explorer, copy its path or uninstall it.

**Your own shortcuts.** Make `insta` open instagram.com, or give any word a file, folder or website. Add them in Settings, or type `shortcut insta instagram.com`.

**Quick answers.** Maths, unit conversion, dates, Base64, timers and web searches, right in the search bar. DuckDuckGo is the default, and you can change it.

**Christmas mode.** Snow falls in the search window. It's off until you turn it on.

**Faster startup.** Windows makes startup apps wait a little after you sign in. Turn on **Start up faster** in Settings > General and EmberBar starts through Task Scheduler instead. It's off by default.

## Things to type

| Type | What you get |
|---|---|
| `chr`, `vsc`, `ntoepad` | Apps, by the start of the name, its initials, or with a typo |
| `report ext:pdf`, `holiday type:image` | Files, with filters such as `in:`, `size:>100mb`, `mod:week` and `-in:node_modules` |
| `bluetooth`, `power options` | Windows settings and Control Panel |
| `github.com` | Opens the site |
| `2^10 * 3`, `10 km to mi`, `b64 hello` | The answer, and Enter copies it |
| `days until 25 dec`, `today + 30 days` | How many days, or which date |
| `timer 10m tea` | A notification when the time is up |
| `volume up`, `mute`, `next track` | Sound and music |
| `>` | Switch between open windows |
| `g rust lifetimes` | Web search (`g`, `ddg`, `yt`, `gh`, `wiki`) |
| `note call the dentist` | Adds a line to your notes file |
| `lock`, `sleep`, `restart` | System actions |
| `settings` or the gear | Settings |
| `?` | Every filter and prefix |

| Keys | |
|---|---|
| <kbd>Ctrl</kbd> + <kbd>Enter</kbd> | Show a file in Explorer |
| <kbd>Shift</kbd> + <kbd>Space</kbd> | Preview it |
| <kbd>Ctrl</kbd> + <kbd>C</kbd> | Copy its path |
| <kbd>Ctrl</kbd> + <kbd>,</kbd> | Settings |

The default hotkey is <kbd>Alt</kbd> + <kbd>Space</kbd>. You can change it in Settings > General, including to <kbd>Win</kbd> on its own or <kbd>Ctrl</kbd> twice.

Everything is saved in `%APPDATA%\EmberBar\config.toml`. A few extras, such as folders to skip and your own web searches, are only in that file, and each one is explained at the top.

## Updates

EmberBar checks when it starts, and again when you open it if the last check was more than 6 hours ago. If there's no connection yet, it tries again by itself. A new version shows up under **News** when you open EmberBar, and so does the result when you check by hand.

Choose what happens in Settings > General > Updates:

- **Notify** (the default) tells you about a new version. Press Enter on it to download and install it. EmberBar then opens again to show that it worked.
- **Auto** installs new versions by itself while the search bar is closed.
- **Off** never checks. You can still check by hand in Settings > More.

Updating itself needs the setup version. If you only downloaded `emberbar.exe`, it links you to the new release instead.

## Privacy

There's no telemetry. The only thing EmberBar does online by itself is ask GitHub whether there's a new version, and you can turn that off.

## Building

You need Rust, plus [Inno Setup 6](https://jrsoftware.org/isinfo.php) if you want the installer.

```powershell
cargo test --workspace
.\packaging\package.ps1
```

| Crate | |
|---|---|
| `emberbar` | The app |
| `emberbar-core` | The index and search |
| `emberbar-indexer` | The file search service |
| `emberbar-bench` | Compares search speed with [Everything](https://www.voidtools.com/) |

## Credits

EmberBar is made by [denisxd7](https://github.com/denisxd7). It is based on [Heimdall](https://github.com/Kryzern/Heimdall) by Ethan Dsouza (Kryzern), whose search engine, file indexer and glass effect it builds on.

[MIT license](LICENSE). Found a problem? [Open an issue](https://github.com/denisxd7/EmberBar/issues).
