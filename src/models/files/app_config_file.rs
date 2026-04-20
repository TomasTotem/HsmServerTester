use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfigFile{
    pub config_path: String,
}