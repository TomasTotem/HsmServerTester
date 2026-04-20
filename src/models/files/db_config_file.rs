use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct DBConfigFile{
    pub log_path: String,
    pub logs_enabled: bool,
}