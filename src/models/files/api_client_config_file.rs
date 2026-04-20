use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApiClientConfigFile{
    pub server_ip: String,
    pub server_port: u16,
    pub server_timeout_ms: u64,
    pub use_https: bool,
    pub log_path: String,
    pub logs_enabled: bool,
    pub paths: Vec<PathEntryFile>,
}

#[derive(Debug, Deserialize)]
pub struct PathEntryFile{
    pub path: String,
    pub entry_type: String,
}
