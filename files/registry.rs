//! Windows registry read helpers for Total Commander Pocket.

pub const APP_KEY: &str = "Software\\Total\\Total Commander Pocket";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Total Commander Pocket";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Total Commander Pocket") },
        RegValue { name: "Version",     value: String::from("v4.5.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Total Commander Pocket") },
        RegValue { name: "Publisher",       value: String::from("Total") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Total Commander Pocket\\uninstall.exe\"") },
    ]
}
