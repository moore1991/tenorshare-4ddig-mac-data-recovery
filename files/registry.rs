//! Windows registry read helpers for Tenorshare 4Ddig Mac Data Recovery.

pub const APP_KEY: &str = "Software\\Tenorshare\\Tenorshare 4Ddig Mac Data Recovery";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tenorshare 4Ddig Mac Data Recovery";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tenorshare 4Ddig Mac Data Recovery") },
        RegValue { name: "Version",     value: String::from("v2.5.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tenorshare 4Ddig Mac Data Recovery") },
        RegValue { name: "Publisher",       value: String::from("Tenorshare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tenorshare 4Ddig Mac Data Recovery\\uninstall.exe\"") },
    ]
}
