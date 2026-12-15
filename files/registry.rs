//! Windows registry read helpers for Speedgrade Cc.

pub const APP_KEY: &str = "Software\\Speedgrade\\Speedgrade Cc";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Speedgrade Cc";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Speedgrade Cc") },
        RegValue { name: "Version",     value: String::from("v1.4.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Speedgrade Cc") },
        RegValue { name: "Publisher",       value: String::from("Speedgrade") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Speedgrade Cc\\uninstall.exe\"") },
    ]
}
