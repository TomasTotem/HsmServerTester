use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::{fs, thread};
use chrono::Local;
use crate::models::logs::log_message::{LogMessage, LogType};
#[derive(Debug, Clone)]
pub struct LogService{
    log_file_name: String,
    log_path: PathBuf,
    logs_enabled: bool,
    logs_sender: Sender<LogMessage>,
}

impl LogService {
    pub fn new(log_file_name: &str, log_path: PathBuf, logs_enabled: bool, version: &str) -> LogService {
        let (sender, receiver) = mpsc::channel();

        let new_log_service = LogService {
            log_file_name: log_file_name.to_string(),
            log_path: PathBuf::from(log_path),
            logs_enabled,
            logs_sender: sender,
        };

        let first_message = format!("***** - {version}");
        new_log_service.write_log(&first_message, LogType::Empty);
        let log_service_clone = new_log_service.clone();
        thread::spawn(move || {
            log_service_clone.log_writer_loop(receiver);
        });
        new_log_service
    }

    fn log_writer_loop(&self, rx: Receiver<LogMessage>) {
        for log in rx {
            if let Err(e) = self.write_to_file(&log) {
                eprintln!("Failed to write log: {}", e);
            }
        }
    }

    fn write_to_file(&self, log_message: &LogMessage) -> std::io::Result<()> {
        if(self.logs_enabled) {
            let date: String = Local::now().format("%Y_%m_%d").to_string();
            let file_name = format!(r#"{}_{date}.log"#,&self.log_file_name);
            let log_folder_path = self.log_path.clone();
            let complete_file_path = self.log_path.join(file_name);
            if !&log_folder_path.exists() {
                fs::create_dir_all(&log_folder_path)?;
            }
            // Create or open the log file
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&complete_file_path)
                .expect("Failed to open log file");

            let mut writer = BufWriter::new(file);

            let mut message = log_message.datetime.format("%H:%M:%S").to_string();
            let milliseconds = log_message.datetime.timestamp_subsec_millis();
            message = format!("{}.{:04}", message, milliseconds);
            match log_message.log_type {
                LogType::Info       => message.push_str(" - INF - "),
                LogType::Empty      => message.push_str(" - --- - "),
                LogType::Error      => message.push_str(" - ERR - "),
                LogType::Send       => message.push_str(" - SND - "),
                LogType::Receive    => message.push_str(" - REC - "),
                _ => {}
            }
            message.push_str(log_message.message.as_str());
            message.push_str("\n");

            writer.write_all(message.as_bytes())?;
            writer.flush()?;
        }
        Ok(())
    }

    pub fn write_log(&self, log_message: &str, log_type: LogType){
        let log_time = Local::now();
        let new_log_message = LogMessage{
            message: log_message.parse().unwrap(),
            datetime: log_time,
            log_type
        };
        self.logs_sender.send(new_log_message).expect("Failed to send log message");
    }
}
