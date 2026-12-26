//! Windows registry read helpers for Notepad Plus Plus Portable 8 7.

pub const APP_KEY: &str = "Software\\Notepad\\Notepad Plus Plus Portable 8 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Notepad Plus Plus Portable 8 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Notepad Plus Plus Portable 8 7") },
        RegValue { name: "Version",     value: String::from("v3.4.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Notepad Plus Plus Portable 8 7") },
        RegValue { name: "Publisher",       value: String::from("Notepad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Notepad Plus Plus Portable 8 7\\uninstall.exe\"") },
    ]
}
