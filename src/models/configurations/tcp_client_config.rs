use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct TcpClientConfig{
    pub server_name: String,
    pub server_ip: Ipv4Addr,
    pub server_port: u16,
    pub server_header_type: HeaderTypes,
    pub server_timeout: Duration,
    pub log_path: PathBuf,
    pub logs_enabled: bool,
}

#[derive(Debug, Clone)]
pub enum HeaderTypes{
    H4,
    H4Plus,
    Binary,
    BinaryPlus,
    None,
}