use std::path::PathBuf;

#[derive(Debug)]
pub struct ApiControllerConfig{
    pub controller_port: u16,
    pub log_path: PathBuf,
    pub logs_enabled: bool,
}