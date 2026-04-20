use std::path;
use std::path::PathBuf;
use chrono::{DateTime, Local};
#[derive(Debug, Clone)]
pub struct LogMessage {
    pub message: String,
    pub datetime: DateTime<Local>,
    pub log_type: LogType
}

#[derive(Clone, Debug)]
pub enum LogType {
    Send,
    Receive,
    Error,
    Info,
    Warning,
    Empty
}