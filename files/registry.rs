//! Windows registry read helpers for Uad Emt 140 Plate Reverb.

pub const APP_KEY: &str = "Software\\Uad\\Uad Emt 140 Plate Reverb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Uad Emt 140 Plate Reverb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Uad Emt 140 Plate Reverb") },
        RegValue { name: "Version",     value: String::from("v1.0.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Uad Emt 140 Plate Reverb") },
        RegValue { name: "Publisher",       value: String::from("Uad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Uad Emt 140 Plate Reverb\\uninstall.exe\"") },
    ]
}
