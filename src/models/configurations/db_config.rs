use std::path::PathBuf;

#[derive(Debug)]
pub struct DBConfig{
    pub log_path: PathBuf,
    pub logs_enabled: bool,
}