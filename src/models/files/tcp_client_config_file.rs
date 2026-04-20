use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TcpClientConfigFile{
    pub server_name: String,
    pub server_ip: String,
    pub server_port: u16,
    pub server_header_type: String,
    pub server_timeout_ms: u64,
    pub log_path: String,
    pub logs_enabled: bool,
}