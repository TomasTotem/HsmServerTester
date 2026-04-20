use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TcpListenerConfigFile {
    pub listener_name: String,
    pub listener_port: u16,
    pub listener_header_type: String,
    pub log_path: String,
    pub logs_enabled: bool,
}