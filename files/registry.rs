//! Windows registry read helpers for Pinecone Cli.

pub const APP_KEY: &str = "Software\\Pinecone\\Pinecone Cli";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pinecone Cli";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pinecone Cli") },
        RegValue { name: "Version",     value: String::from("v3.4.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pinecone Cli") },
        RegValue { name: "Publisher",       value: String::from("Pinecone") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pinecone Cli\\uninstall.exe\"") },
    ]
}
