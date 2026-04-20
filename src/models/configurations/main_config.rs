use std::path::PathBuf;

#[derive(Debug)]
pub struct MainConfig{
    pub log_path: PathBuf,
    pub logs_enabled: bool,
}