use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApiControllerConfigFile{
    pub controller_port: u16,
    pub log_path: String,
    pub logs_enabled: bool,
}