//! Windows registry read helpers for Restream Desktop.

pub const APP_KEY: &str = "Software\\Restream\\Restream Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Restream Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Restream Desktop") },
        RegValue { name: "Version",     value: String::from("v1.9.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Restream Desktop") },
        RegValue { name: "Publisher",       value: String::from("Restream") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Restream Desktop\\uninstall.exe\"") },
    ]
}
