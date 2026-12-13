//! Windows registry read helpers for Tracktion Biotek 2.

pub const APP_KEY: &str = "Software\\Tracktion\\Tracktion Biotek 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tracktion Biotek 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tracktion Biotek 2") },
        RegValue { name: "Version",     value: String::from("v3.5.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tracktion Biotek 2") },
        RegValue { name: "Publisher",       value: String::from("Tracktion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tracktion Biotek 2\\uninstall.exe\"") },
    ]
}
