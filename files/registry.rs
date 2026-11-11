//! Windows registry read helpers for Invideo Ai Pro.

pub const APP_KEY: &str = "Software\\Invideo\\Invideo Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Invideo Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Invideo Ai Pro") },
        RegValue { name: "Version",     value: String::from("v1.6.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Invideo Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Invideo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Invideo Ai Pro\\uninstall.exe\"") },
    ]
}
