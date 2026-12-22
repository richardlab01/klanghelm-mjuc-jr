//! Windows registry read helpers for Klanghelm Mjuc Jr.

pub const APP_KEY: &str = "Software\\Klanghelm\\Klanghelm Mjuc Jr";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Klanghelm Mjuc Jr";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Klanghelm Mjuc Jr") },
        RegValue { name: "Version",     value: String::from("v1.4.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Klanghelm Mjuc Jr") },
        RegValue { name: "Publisher",       value: String::from("Klanghelm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Klanghelm Mjuc Jr\\uninstall.exe\"") },
    ]
}
