//! Windows registry read helpers for Star Downloader Pro.

pub const APP_KEY: &str = "Software\\Star\\Star Downloader Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Star Downloader Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Star Downloader Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Star Downloader Pro") },
        RegValue { name: "Publisher",       value: String::from("Star") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Star Downloader Pro\\uninstall.exe\"") },
    ]
}
