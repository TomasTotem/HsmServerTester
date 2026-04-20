use std::net::{Ipv4Addr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::Mutex,
};
use anyhow::Result;
use tokio::net::windows::named_pipe::PipeMode::Message;
use crate::models::configurations::tcp_client_config::{HeaderTypes, TcpClientConfig};
use crate::models::logs::log_message::LogType;
use crate::services::logs::log_service::LogService;

#[derive(Debug, Clone)]
pub struct TcpClientService{
    tcp_client_config: TcpClientConfig,
    message_sequence_number: Arc<AtomicU64>,
    sequence_number_required: bool,
    log_service: LogService,
    connection: Arc<Mutex<Option<TcpStream>>>,
}

impl TcpClientService {
    pub fn new(tcp_client_config: TcpClientConfig, sequence_number_required: bool, version: String) -> TcpClientService {
        let log_service = LogService::new(&tcp_client_config.server_name,tcp_client_config.log_path.clone(), tcp_client_config.logs_enabled, &version);
        TcpClientService{
            tcp_client_config,
            message_sequence_number: Arc::new(AtomicU64::new(1)),
            sequence_number_required,
            log_service,
            connection: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn send_and_get_response(&mut self, message: String) -> Result<String> {
        let complete_message: String;
        self.log_service.write_log(&message, LogType::Send);
        if(self.sequence_number_required) {
            let sequence_number = self.next_sequence();
            complete_message = format!("{:05}{}", sequence_number, message);
        }else{
            complete_message = message;
        }
        let message_bytes = self.format_message(complete_message);
        let response_bytes: Result<Vec<u8>> = self.send_message(Vec::from(message_bytes)).await;
        match response_bytes {
            Ok(response_bytes) => {
                let response = self.get_formated_response_string(response_bytes);
                match response {
                    Ok(response) => {
                        self.log_service.write_log(&response, LogType::Receive);
                        Ok(response)
                    },
                    Err(e) =>{
                        Err(anyhow::anyhow!(e))
                    }
                }
            },
            Err(e) => {
                let error_message = format!("Error sending message - {}", e);
                self.log_service.write_log(&error_message, LogType::Error);
                Err(anyhow::anyhow!(error_message))
            }
        }
    }

    async fn send_message(&self, message: Vec<u8>) -> Result<Vec<u8>> {
        let mut connection_guard = self.connection.lock().await;

        // Connect if not already connected
        if connection_guard.is_none() {
            let complete_address = format!("{}:{}", self.tcp_client_config.server_ip, self.tcp_client_config.server_port);
            let stream = TcpStream::connect(complete_address).await?;
            *connection_guard = Some(stream);
        }

        // Send message
        if let Some(stream) = connection_guard.as_mut() {
            stream.write_all(&message).await?;

            // Read response
            let mut buffer = vec![0; 1024];
            let bytes_read = stream.read(&mut buffer).await?;
            buffer.truncate(bytes_read);
            Ok(buffer)
        } else {
            Err(anyhow::anyhow!("Failed to establish connection"))
        }
    }

    fn format_message(&self, message: String) -> Vec<u8> {
        let message_bytes = message.as_bytes().to_vec();
        let message_length = message_bytes.len();
        let header_bytes = self.get_message_header(message_length);
        let mut result = header_bytes;
        result.extend(message_bytes);
        result
    }

    fn get_message_header(&self, message_length: usize) -> Vec<u8> {
        let mut result: Vec<u8> = Vec::new();
        let header_length = self.get_header_length();
        match self.tcp_client_config.server_header_type {
            HeaderTypes::H4 => {
                result = format!("{:04}", message_length).as_bytes().to_vec();
            },
            HeaderTypes::H4Plus => {
                let complete_message_length = header_length + message_length;
                result = format!("{:04}", complete_message_length).as_bytes().to_vec();
            },
            HeaderTypes::Binary => {
                result = (message_length as u16).to_be_bytes().to_vec()
            },
            HeaderTypes::BinaryPlus => {
                let complete_message_length = header_length + message_length;
                result = (complete_message_length as u16).to_be_bytes().to_vec()
            },
            HeaderTypes::None => {},
        };
        result
    }

    fn get_header_length(&self) -> usize {
        match self.tcp_client_config.server_header_type {
            HeaderTypes::H4 => 4,
            HeaderTypes::H4Plus => 4,
            HeaderTypes::Binary => 2,
            HeaderTypes::BinaryPlus => 2,
            HeaderTypes::None => 0,
        }
    }

    fn get_formated_response_string(&self, response_bytes: Vec<u8>) -> Result<String> {
        let mut complete_message = response_bytes;
        let complete_response: Vec<u8>;
        let mut header_length = self.get_header_length();
        if(self.sequence_number_required) {
            header_length = header_length + 5;
        }
        if(complete_message.len() < header_length ){
            return Err(anyhow::anyhow!("Response not in correct format"));
        }
        complete_response = complete_message.split_off(header_length);
        let response_string = String::from_utf8(complete_response);
        match response_string {
            Ok(response_string) => {
                Ok(response_string)
            },
            Err(e) => {
                Err(anyhow::anyhow!(e))
            }
        }
    }

    fn next_sequence(&self) -> u64 {
        self.message_sequence_number.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
            if current >= 99999 {
                Some(1)
            } else {
                Some(current + 1)
            }
        }).unwrap_or_else(|x| x)
    }
}