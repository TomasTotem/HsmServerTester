use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug)]
pub struct ApiClientConfig {
    pub server_ip: Ipv4Addr,
    pub server_port: u16,
    pub server_timeout: Duration,
    pub use_https: bool,
    pub log_path: PathBuf,
    pub logs_enabled: bool,
    pub paths: Vec<PathEntry>,
}

#[derive(Debug)]
pub struct PathEntry{
    pub path: String,
    pub entry_type: HttpMethodType,
}

#[derive(Debug)]
pub enum HttpMethodType {
    GET,
    POST,
}