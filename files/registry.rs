//! Windows registry read helpers for Topcon Magnet Office.

pub const APP_KEY: &str = "Software\\Topcon\\Topcon Magnet Office";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Topcon Magnet Office";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Topcon Magnet Office") },
        RegValue { name: "Version",     value: String::from("v1.1.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Topcon Magnet Office") },
        RegValue { name: "Publisher",       value: String::from("Topcon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Topcon Magnet Office\\uninstall.exe\"") },
    ]
}
