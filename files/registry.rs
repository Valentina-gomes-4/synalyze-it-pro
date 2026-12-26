//! Windows registry read helpers for Synalyze It Pro.

pub const APP_KEY: &str = "Software\\Synalyze\\Synalyze It Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synalyze It Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synalyze It Pro") },
        RegValue { name: "Version",     value: String::from("v2.9.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synalyze It Pro") },
        RegValue { name: "Publisher",       value: String::from("Synalyze") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synalyze It Pro\\uninstall.exe\"") },
    ]
}
