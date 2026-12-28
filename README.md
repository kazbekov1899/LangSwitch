# LangSwitch

**English** | [Қазақша](README.kk.md) | [Русский](README.ru.md)

Switches to the input language you want with a short tap of a modifier key. Each language has its own
key, so you never need to remember which layout is active.

| Tap | Windows | macOS |
|---|---|---|
| Left Shift | Russian | Russian |
| Right Shift | English | English |
| Right Ctrl / Right Option | Kazakh | Kazakh |

Keys and languages are configurable. On Windows you can assign up to 6 different languages:
one each for left and right Shift, Ctrl and Alt. Holding the key longer than the threshold (150 ms by default, adjustable in settings), combining it
with another key or clicking the mouse works as usual: Shift+letter, Ctrl+C, Shift+click.

Downloads are published on the [Releases](../../releases) page. The app interface is in Russian.

## Windows

Unpack `LangSwitch-windows.zip` into any folder and run `LangSwitch.exe`. There is nothing to install;
settings are stored in `LangSwitch.ini` next to the program.

- Double-click the tray icon for settings, right-click it for the menu.
- The file is not signed, so SmartScreen may show a warning: "More info" → "Run anyway".
- In windows running as administrator, only a LangSwitch that also runs as administrator can switch the
  language (tray menu item "Перезапустить от администратора", restart as administrator). Autostart
  enabled in this mode keeps these rights.

## macOS

> The macOS version is still being tested: some features may not work as expected.

Requires macOS 11 or later, Apple Silicon or Intel.

1. Open `LangSwitch-macos.dmg` and drag `LangSwitch.app` to Applications.
2. Run it. The app is not notarized by Apple, so macOS will block it: open
   "System Settings → Privacy & Security" and click "Open Anyway".
3. Allow "Input Monitoring" for LangSwitch in the same section. If macOS offers to restart the app, agree.

Click the menu bar icon and choose "Настройки…" (Settings) to pick keys, languages and the hold threshold.
Launching LangSwitch again also opens this window. Settings are stored in
`~/Library/Application Support/LangSwitch/config.ini`.

- After an update you need to grant "Input Monitoring" again: remove LangSwitch from the list and add it
  back. This is how macOS treats apps without a developer certificate.
- The language does not switch while the cursor is in a password field: macOS hides key presses there.

## Privacy

LangSwitch only looks at which key is pressed and released, to tell a short tap from a combination.
Key presses are never recorded or sent anywhere, and the app does not access the network.

## Building

Requires [Rust](https://rustup.rs).

```powershell
.\build.ps1                        # Windows → dist\LangSwitch.exe
```

```bash
bash packaging/macos/package.sh    # macOS → dist/LangSwitch.app, LangSwitch-macos.zip and .dmg
```

Tests: `cargo test`. GitHub Actions builds both versions on every push, and a tag such as `v2.1.0`
creates a release.

| Where | What |
|---|---|
| `src/tap.rs` | short tap detection, shared by both systems |
| `src/windows/` | tray, settings window, Raw Input |
| `src/macos/` | menu bar, event tap, input sources |
| `build.rs` | exe resources without rc.exe or windres |
| `tools/make-icons.ps1` | `.ico` icons from PNG |
