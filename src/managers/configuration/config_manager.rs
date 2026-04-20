use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;
use std::env;
use std::fs;
use crate::managers::data::json_manager;
use crate::models::configurations::all_configs::AllConfigs;
use crate::models::configurations::api_client_config::{ApiClientConfig, HttpMethodType, PathEntry};
use crate::models::configurations::api_controller_config::ApiControllerConfig;
use crate::models::configurations::db_config::DBConfig;
use crate::models::configurations::main_config::MainConfig;
use crate::models::configurations::tcp_client_config::{HeaderTypes, TcpClientConfig};
use crate::models::configurations::tcp_listener_config::TcpListenerConfig;
use crate::models::files::app_config_file::AppConfigFile;
use crate::models::files::db_config_file::DBConfigFile;
use crate::models::files::main_config_file::MainConfigFile;
use crate::models::files::tcp_listener_config_file::TcpListenerConfigFile;
use crate::models::files::tcp_client_config_file::TcpClientConfigFile;
use crate::models::files::api_client_config_file::ApiClientConfigFile;
use crate::models::files::api_controller_config_file::ApiControllerConfigFile;
pub fn get_config() -> AllConfigs{
    let app_config_path = get_app_config_path();
    let app_config_data = fs::read_to_string(&app_config_path).expect("Failed to read app_config.json");
    let app_config: AppConfigFile = json_manager::to_object(&app_config_data).expect("Failed to parse app_config.json");

    AllConfigs{
        main_config: get_main_config(&app_config),
        db_config: get_db_config(&app_config),
        tcp_listener_config: get_tcp_listener_config(&app_config),
        license_tcp_client_config: get_tcp_client_config(&app_config, "LicenseServer"),
        api_client_config: get_api_client_config(&app_config),
        api_controller_config: get_api_controller_config(&app_config),
    }
}

fn get_app_config_path() -> PathBuf {
    if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
        return PathBuf::from(manifest_dir).join("app_config.json");
    }

    let exe_dir = env::current_exe()
        .expect("Failed to get executable path")
        .parent()
        .expect("Executable has no parent directory")
        .to_path_buf();

    exe_dir.join("app_config.json")
}

fn get_header_type(header_type_str: &str) -> HeaderTypes{
    let header_type_str_upper = header_type_str.to_uppercase();
    match header_type_str_upper.as_str() {
        "H4" => HeaderTypes::H4,
        "H4Plus" => HeaderTypes::H4Plus,
        "BINARY" => HeaderTypes::Binary,
        "BINARYPLUS" => HeaderTypes::BinaryPlus,
        "None" => HeaderTypes::None,
        &_ => panic!("Invalid header type")
    }
}

fn get_http_method_type(http_method_type_str: &str) -> HttpMethodType{
    let http_method_type_str_upper = http_method_type_str.to_uppercase();
    match http_method_type_str_upper.as_str() {
        "POST" => HttpMethodType::POST,
        "GET" => HttpMethodType::GET,
        &_ => panic!("Invalid http method type")
    }
}

fn get_main_config(app_config: &AppConfigFile) -> MainConfig{
    let main_config_path = PathBuf::from(&app_config.config_path).join("Main").join("main_config.json");
    let main_config_data = fs::read_to_string(&main_config_path).expect("Failed to read main_config.json");
    let main_config_file: MainConfigFile = json_manager::to_object(&main_config_data).expect("Failed to parse main_config.json");
    MainConfig{
        log_path: PathBuf::from(main_config_file.log_path),
        logs_enabled: main_config_file.logs_enabled,
    }
}

fn get_db_config(app_config: &AppConfigFile) -> DBConfig{
    let db_config_path = PathBuf::from(&app_config.config_path).join("Database").join("db_config.json");
    let db_config_data = fs::read_to_string(&db_config_path).expect("Failed to read db_config.json");
    let db_config_file: DBConfigFile = json_manager::to_object(&db_config_data).expect("Failed to parse db_config.json");
    DBConfig{
        log_path: PathBuf::from(db_config_file.log_path),
        logs_enabled: db_config_file.logs_enabled,
    }
}

fn get_tcp_listener_config(app_config: &AppConfigFile) -> TcpListenerConfig{
    let tcp_listener_config_path = PathBuf::from(&app_config.config_path).join("TcpListener").join("tcp_listener_config.json");
    let tcp_listener_config_data = fs::read_to_string(&tcp_listener_config_path).expect("Failed to read tcp_listener_config.json");
    let tcp_listener_config_file: TcpListenerConfigFile = json_manager::to_object(&tcp_listener_config_data).expect("Failed to parse tcp_listener_config.json");
    TcpListenerConfig{
        listener_name: tcp_listener_config_file.listener_name,
        listener_port: tcp_listener_config_file.listener_port,
        listener_header_type: get_header_type(&tcp_listener_config_file.listener_header_type),
        log_path: PathBuf::from(tcp_listener_config_file.log_path),
        logs_enabled: tcp_listener_config_file.logs_enabled,
    }
}

fn get_tcp_client_config(app_config: &AppConfigFile, tcp_client_name: &str) -> TcpClientConfig{
    let filename = format!("{tcp_client_name}_tcp_client_config.json");
    let tcp_client_config_path = PathBuf::from(&app_config.config_path).join("TcpClient").join(filename);
    let tcp_client_config_data = fs::read_to_string(&tcp_client_config_path).expect("Failed to read tcp_client_config.json");
    let tcp_client_config_file: TcpClientConfigFile = json_manager::to_object(&tcp_client_config_data).expect("Failed to parse tcp_client_config.json");
    TcpClientConfig{
        server_name: String::from(tcp_client_config_file.server_name),
        server_port: tcp_client_config_file.server_port,
        server_ip: Ipv4Addr::from_str(&tcp_client_config_file.server_ip).expect("Invalid tcp client IPv4 address in tcp_client_config.json"),
        server_header_type: get_header_type(&tcp_client_config_file.server_header_type),
        server_timeout: Duration::from_millis(tcp_client_config_file.server_timeout_ms),
        log_path: PathBuf::from(tcp_client_config_file.log_path),
        logs_enabled: tcp_client_config_file.logs_enabled,
    }
}

fn get_api_client_config(app_config: &AppConfigFile) -> ApiClientConfig{
    let api_client_config_path = PathBuf::from(&app_config.config_path).join("ApiClient").join("api_client_config.json");
    let api_client_config_data = fs::read_to_string(&api_client_config_path).expect("Failed to read api_client_config.json");
    let api_client_config_file: ApiClientConfigFile = json_manager::to_object(&api_client_config_data).expect("Failed to parse api_client_config.json");
    let mut path_entries: Vec<PathEntry> = Vec::new();
    for path_entry_file in api_client_config_file.paths{
        let new_path_entry = PathEntry{
            path: String::from(path_entry_file.path),
            entry_type: get_http_method_type(&path_entry_file.entry_type)
        };
        path_entries.push(new_path_entry);
    }
    ApiClientConfig{
        server_ip: Ipv4Addr::from_str(&api_client_config_file.server_ip).expect("Invalid api client IPv4 address in api_client_config.json"),
        server_port: api_client_config_file.server_port,
        server_timeout: Duration::from_millis(api_client_config_file.server_timeout_ms),
        use_https: api_client_config_file.use_https,
        log_path: PathBuf::from(api_client_config_file.log_path),
        logs_enabled: api_client_config_file.logs_enabled,
        paths: path_entries
    }
}

fn get_api_controller_config(app_config: &AppConfigFile) -> ApiControllerConfig{
    let api_controller_config_path = PathBuf::from(&app_config.config_path).join("ApiController").join("api_controller_config.json");
    let api_controller_config_data = fs::read_to_string(&api_controller_config_path).expect("Failed to read api_controller_config.json");
    let api_client_config_file: ApiControllerConfigFile = json_manager::to_object(&api_controller_config_data).expect("Failed to parse api_controller_config.json");
    ApiControllerConfig{
        controller_port: api_client_config_file.controller_port,
        log_path: PathBuf::from(api_client_config_file.log_path),
        logs_enabled: api_client_config_file.logs_enabled,
    }
}

