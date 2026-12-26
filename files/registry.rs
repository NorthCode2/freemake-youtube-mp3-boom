//! Windows registry read helpers for Freemake Youtube Mp3 Boom.

pub const APP_KEY: &str = "Software\\Freemake\\Freemake Youtube Mp3 Boom";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Freemake Youtube Mp3 Boom";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Freemake Youtube Mp3 Boom") },
        RegValue { name: "Version",     value: String::from("v3.2.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Freemake Youtube Mp3 Boom") },
        RegValue { name: "Publisher",       value: String::from("Freemake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Freemake Youtube Mp3 Boom\\uninstall.exe\"") },
    ]
}
