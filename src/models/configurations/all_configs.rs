use crate::models::configurations::db_config::DBConfig;
use crate::models::configurations::main_config::MainConfig;
use crate::models::configurations::tcp_client_config::TcpClientConfig;
use crate::models::configurations::api_client_config::ApiClientConfig;
use crate::models::configurations::api_controller_config::ApiControllerConfig;
use crate::models::configurations::tcp_listener_config::TcpListenerConfig;

#[derive(Debug)]
pub struct AllConfigs{
    pub main_config: MainConfig,
    pub db_config: DBConfig,
    pub license_tcp_client_config: TcpClientConfig,
    pub api_client_config: ApiClientConfig,
    pub api_controller_config: ApiControllerConfig,
    pub tcp_listener_config: TcpListenerConfig,
}