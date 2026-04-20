use std::path::PathBuf;
use crate::models::configurations::tcp_client_config::HeaderTypes;

#[derive(Debug)]
pub struct TcpListenerConfig {
    pub listener_name: String,
    pub listener_port: u16,
    pub listener_header_type: HeaderTypes,
    pub log_path: PathBuf,
    pub logs_enabled: bool,
}