//! Windows registry read helpers for Litellm.

pub const APP_KEY: &str = "Software\\Litellm\\Litellm";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Litellm";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Litellm") },
        RegValue { name: "Version",     value: String::from("v4.5.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Litellm") },
        RegValue { name: "Publisher",       value: String::from("Litellm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Litellm\\uninstall.exe\"") },
    ]
}
