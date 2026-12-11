//! Windows registry read helpers for Netbox.

pub const APP_KEY: &str = "Software\\Netbox\\Netbox";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Netbox";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Netbox") },
        RegValue { name: "Version",     value: String::from("v2.7.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Netbox") },
        RegValue { name: "Publisher",       value: String::from("Netbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Netbox\\uninstall.exe\"") },
    ]
}
