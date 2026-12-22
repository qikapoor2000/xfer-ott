//! Windows registry read helpers for Xfer Ott.

pub const APP_KEY: &str = "Software\\Xfer\\Xfer Ott";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xfer Ott";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xfer Ott") },
        RegValue { name: "Version",     value: String::from("v2.6.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xfer Ott") },
        RegValue { name: "Publisher",       value: String::from("Xfer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xfer Ott\\uninstall.exe\"") },
    ]
}
