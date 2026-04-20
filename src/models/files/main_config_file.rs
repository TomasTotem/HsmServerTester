use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct MainConfigFile{
    pub log_path: String,
    pub logs_enabled: bool,
}