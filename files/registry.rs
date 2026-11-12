//! Windows registry read helpers for Sandra Platinum 2026.

pub const APP_KEY: &str = "Software\\Sandra\\Sandra Platinum 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sandra Platinum 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sandra Platinum 2026") },
        RegValue { name: "Version",     value: String::from("v2.6.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sandra Platinum 2026") },
        RegValue { name: "Publisher",       value: String::from("Sandra") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sandra Platinum 2026\\uninstall.exe\"") },
    ]
}
