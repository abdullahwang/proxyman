//! Windows registry read helpers for Proxyman.

pub const APP_KEY: &str = "Software\\Proxyman\\Proxyman";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Proxyman";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Proxyman") },
        RegValue { name: "Version",     value: String::from("v4.1.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Proxyman") },
        RegValue { name: "Publisher",       value: String::from("Proxyman") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Proxyman\\uninstall.exe\"") },
    ]
}
