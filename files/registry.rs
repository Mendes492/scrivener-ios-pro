//! Windows registry read helpers for Scrivener Ios Pro.

pub const APP_KEY: &str = "Software\\Scrivener\\Scrivener Ios Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Scrivener Ios Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Scrivener Ios Pro") },
        RegValue { name: "Version",     value: String::from("v1.5.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Scrivener Ios Pro") },
        RegValue { name: "Publisher",       value: String::from("Scrivener") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Scrivener Ios Pro\\uninstall.exe\"") },
    ]
}
