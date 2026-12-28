//! Запуск при входе: LaunchAgent в ~/Library/LaunchAgents.

use std::fs;
use std::path::PathBuf;

use super::config::home;

const LABEL: &str = "app.langswitch.LangSwitch";

fn plist_path() -> PathBuf {
    home().join("Library/LaunchAgents").join(format!("{LABEL}.plist"))
}

fn plist(exe: &str) -> String {
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>{LABEL}</string>
    <key>AssociatedBundleIdentifiers</key><string>{LABEL}</string>
    <key>ProgramArguments</key><array><string>{exe}</string></array>
    <key>RunAtLoad</key><true/>
    <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
"#
    )
}

fn exe() -> Result<String, String> {
    let p = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
    // Скачанную программу, которую не перенесли, macOS запускает из временной копии.
    if p.contains("/AppTranslocation/") {
        return Err("Сначала перенесите LangSwitch в папку «Программы» и запустите оттуда.".into());
    }
    Ok(p)
}

pub fn enabled() -> bool {
    plist_path().exists()
}

pub fn set(enable: bool) -> Result<(), String> {
    let path = plist_path();
    if !enable {
        return fs::remove_file(path).map_err(|e| e.to_string());
    }
    let text = plist(&exe()?);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(path, text).map_err(|e| e.to_string())
}

/// Если программу перенесли в другую папку — обновить путь.
pub fn refresh() {
    if let (Ok(old), Ok(exe)) = (fs::read_to_string(plist_path()), exe()) {
        let new = plist(&exe);
        if old != new {
            let _ = fs::write(plist_path(), new);
        }
    }
}
