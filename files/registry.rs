//! Windows registry read helpers for Pdfsam Visual Pro.

pub const APP_KEY: &str = "Software\\Pdfsam\\Pdfsam Visual Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdfsam Visual Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdfsam Visual Pro") },
        RegValue { name: "Version",     value: String::from("v2.2.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdfsam Visual Pro") },
        RegValue { name: "Publisher",       value: String::from("Pdfsam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdfsam Visual Pro\\uninstall.exe\"") },
    ]
}
