//! Windows registry read helpers for Sqlyog Ultimate 14.

pub const APP_KEY: &str = "Software\\Sqlyog\\Sqlyog Ultimate 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sqlyog Ultimate 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sqlyog Ultimate 14") },
        RegValue { name: "Version",     value: String::from("v1.1.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sqlyog Ultimate 14") },
        RegValue { name: "Publisher",       value: String::from("Sqlyog") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sqlyog Ultimate 14\\uninstall.exe\"") },
    ]
}
