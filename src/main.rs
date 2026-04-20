mod models;
mod managers;
mod services;
mod errors;
mod administrators;

//use std::fmt::format;
use std::net::SocketAddr;
// use std::sync::{mpsc, Arc};
use std::sync::{Arc};
//use std::thread;
//use std::time::Duration;
// use axum::{routing::{post, get}, Json, Router};
use axum::{routing::{post}, Json, Router};
use axum::extract::State;
use axum::http::StatusCode;
use reqwest::Client;
use serde::{Deserialize, Serialize};
//use moka::sync::Cache;
use tokio::sync::Mutex;
//use anyhow::{ Result, Context};
use anyhow::{ Result};
//use crate::managers::configuration::config_manager::*;
use crate::managers::cryptography::aes_manager;
//use crate::services::logs::log_service::LogService;
use crate::services::cryptography::ecdh_service::ECDHService;
use crate::managers::data::json_manager;

//Key Exchange ---------------------------------------------------------------------------------------
#[derive(Serialize,Deserialize, Debug)]
pub struct KeyExchangeRequestNorm{
    pub ctl: KeyExchangeRequestCtl
}

#[derive(Serialize,Deserialize, Debug)]
pub struct KeyExchangeRequestCtl{
    pub public_key: String
}

#[derive(Serialize,Deserialize, Debug)]
pub struct KeyExchangeResponseNorm{
    pub response_code: String,
    pub response_message: String,
    pub ctl: KeyExchangeResponseCtl
}
#[derive(Serialize,Deserialize, Debug)]
pub struct KeyExchangeResponseCtl{
    pub key_id: String,
    pub server_public_key:String
}

//Calculate offset - No Validation ---------------------------------------------------------------------
#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetNoValidationRequest {
    pub key_id: String,
    pub ctl: String
}

#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetNoValidationRequestCtl {
    pub pin: String,
    pub pan: String,
    pub with_pin_block: bool,
    pub with_hsm: bool
}

#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetNoValidationResponse{
    pub response_code: String,
    pub response_message: String,
    pub ctl: String
}

#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetNoValidationResponseCtl {
    pub offset: String,
}

//Calculate offset - With Validation -----------------------------------------------------------------
#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetWithValidationRequest{
    pub key_id: String,
    pub ctl: String
}

#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetWithValidationRequestCtl{
    pub new_pin: String,
    pub current_pin: String,
    pub current_offset: String,
    pub pan: String,
    pub with_pin_block: bool,
    pub with_hsm: bool,
}

#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetWithValidationResponse{
    pub response_code: String,
    pub response_message: String,
    pub ctl: String
}

#[derive(Serialize,Deserialize, Debug)]
pub struct OffsetWithValidationResponseCtl{
    pub offset: String,
    pub valid_pin: bool
}

//Validate Pin -------------------- -----------------------------------------------------------------
#[derive(Serialize,Deserialize, Debug)]
pub struct ValidationRequest {
    pub key_id: String,
    pub ctl: String
}

#[derive(Serialize,Deserialize, Debug, Clone)]
pub struct ValidationRequestCtl {
    pub pin: String,
    pub pan: String,
    pub with_pin_block: bool,
    pub current_offset: String,
    pub with_hsm: bool
}

#[derive(Serialize,Deserialize, Debug)]
pub struct ValidationResponse{
    pub response_code: String,
    pub response_message: String,
    pub ctl: String
}

#[derive(Serialize,Deserialize, Debug)]
pub struct ValidationResponseCtl {
    pub valid_pin: bool,
}

pub struct CacheAdmin {
    pub key_id: String,
    pub shared_key: String
}

impl CacheAdmin {
    pub fn new() -> CacheAdmin {
        Self {
            key_id: String::new(),
            shared_key: String::new(),
        }
    }
}

//const SERVER_IP: &str = "172.16.30.2:17000";
const SERVER_IP: &str = "127.0.0.1:17000";

#[tokio::main]
async fn main() {
    let cache_admin = Arc::new(Mutex::new(CacheAdmin::new()));
    let app = Router::new()
        .route("/api/test/key-exchange", post(send_key_exchange_request))
        .route("/api/test/calculate-offset/no-validation", post(calculate_offset_no_validation))
        .route("/api/test/calculate-offset/with-validation", post(calculate_offset_with_validation))
        .route("/api/test/validate-pin", post(validate_pin))
        .route("/grpc/test/key-exchange", post(send_key_exchange_request_grpc))
        .route("/grpc/test/pin-change", post(calculate_offset_no_validation_grpc))
        //.route("/api/test/automatic-tests", post(automatic_tests))
        .with_state(cache_admin);
    let address = SocketAddr::from(([0,0,0,0], 7777));
    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();
    println!("Listening on {}", address);
    axum::serve(listener, app).await.unwrap();
}

async fn send_key_exchange_request(cache_admin: State<Arc<Mutex<CacheAdmin>>>) -> (StatusCode, String){
    println!("Sending key exchange request ***************************************************************************************************");
    let ecdh_service: ECDHService = ECDHService::new();
    let client_public_key_to_send = &ecdh_service.sendable_public_key;
    //println!("public_key_to_send: {}", client_public_key_to_send);
    let request_body: KeyExchangeRequestNorm = KeyExchangeRequestNorm{
        ctl: KeyExchangeRequestCtl{
            public_key: client_public_key_to_send.to_string()
        }
    };
    let request_body_json = json_manager::to_json_str(&request_body);//.expect("JSON serialization failed");
    if request_body_json.is_err() {
        println!("Failed to parse request_body");
        return (StatusCode::BAD_REQUEST, "Failed to parse request_body".to_string());
    }
    let request_body_json = request_body_json.unwrap();
    //println!("request_body_json: {}", request_body_json);
    let http_client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!("http://{}/api/key-exchange",SERVER_IP);
    let response = http_client.post(url).body(request_body_json).send().await;
    match response {
        Ok(response_result) => {
            if response_result.status().is_success() {
                let resp = response_result.text().await; //.expect("Can't get response text");
                if resp.is_err() {
                    println!("Can't get response text");
                }
                let resp = resp.unwrap();
                let key_exchange_result: Result<KeyExchangeResponseNorm, serde_json::Error> = json_manager::to_object(&resp); //.expect("Failed to deserialize key-exchange message.");
                if key_exchange_result.is_err() {
                    println!("✖ Failed to deserialize key-exchange message.");
                    return (StatusCode::BAD_REQUEST, "Failed to deserialize key-exchange message.".to_string());
                }
                let key_exchange_result = key_exchange_result.unwrap();
                println!("✖ key_exchange_result: {:?}", key_exchange_result);
                if key_exchange_result.response_code == "0000" {
                    let shared_key = ecdh_service.generate_shared_key(&key_exchange_result.ctl.server_public_key); //.expect("Failed to generate shared key");
                    if shared_key.is_err() {
                        println!("✖ Failed to generate shared key");
                        return (StatusCode::BAD_REQUEST, "Failed to generate shared key".to_string());
                    }
                    let shared_key = shared_key.unwrap();
                    println!("shared_key: {}", shared_key);
                    cache_admin.lock().await.key_id = key_exchange_result.ctl.key_id;
                    cache_admin.lock().await.shared_key = shared_key;
                    println!("☑ Key Generation Passed");
                    (StatusCode::OK, "Shared Key generated correctly".to_string())
                } else {
                    let message = format!("failed - response code: {}", key_exchange_result.response_code);
                    println!("{}", message);
                    (StatusCode::BAD_REQUEST, message)
                }
            } else {
                let message = format!("Error connecting to http://{}/api/calculate-offset/no-validation - status code: {}", SERVER_IP, response_result.status().as_str());
                println!("{}", message);
                (StatusCode::BAD_REQUEST, message)
            }
        },
        Err(x) => {
            let message = format!("http error: {}", x);
            eprintln!("{}", message);
            (StatusCode::BAD_REQUEST, message)
        }
    }
}

async fn calculate_offset_no_validation(State(cache_admin): State<Arc<Mutex<CacheAdmin>>>, Json(ctl_test): Json<OffsetNoValidationRequestCtl>) -> (StatusCode, String){
    println!("Calculating Offset No-Validation Request ***************************************************************************************");
    let key_id = cache_admin.lock().await.key_id.clone();
    let shared_key= cache_admin.lock().await.shared_key.clone();
    if key_id == String::new() {
        println!("✖ Please make a key exchange before");
        return (StatusCode::BAD_REQUEST, "Please make a key exchange before".to_string());
    }
    /*let ctl_test = OffsetNoValidationRequestCtl{
        pin: "2222".to_string(),
        pan: "5276173000442013".to_string(),
        with_pin_block: false
    };*/
    /*let ctl_test = OffsetNoValidationRequestCtl{
        pin: "D9CD01558924302F".to_string(),
        pan: "1234567890123456".to_string(),
        with_pin_block: true
    };*/
    let ctl_str = json_manager::to_json_str(&ctl_test);//.expect("Failed to serialize OffsetNoValidationRequestCtl");
    if ctl_str.is_err() {
        println!("✖ Failed to serialize OffsetNoValidationRequestCtl");
        return (StatusCode::BAD_REQUEST, "Failed to serialize OffsetNoValidationRequestCtl".to_string());
    }
    let ctl_str = ctl_str.unwrap();
    let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str);//.expect("Failed to encrypt ctl_str");
    if encrypted_ctl.is_err() {
        println!("✖ Failed to encrypt OffsetNoValidationRequestCtl");
        return (StatusCode::BAD_REQUEST, "Failed to encrypt OffsetNoValidationRequestCtl".to_string());
    }
    let encrypted_ctl = encrypted_ctl.unwrap();
    let new_message = OffsetNoValidationRequest {
        key_id,
        ctl: encrypted_ctl,
    };
    let http_client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!("http://{}/api/pin-services/offset/generate/no-validation",SERVER_IP);
    let response = http_client.post(url).json(&new_message).send().await;
    match response {
        Ok(response_result) => {
            if response_result.status().is_success() {
                if response_result.status().is_success() {
                    let resp = response_result.text().await; //.expect("Can't get response text");
                    if resp.is_err() {
                        println!("✖ Can't get response text");
                        return (StatusCode::BAD_REQUEST, "Can't get response text".to_string());
                    }
                    let resp = resp.unwrap();
                    let response_object: Result<OffsetNoValidationResponse, serde_json::Error> = json_manager::to_object(&resp); //.expect("Failed to deserialize OffsetNoValidationResponse");
                    if response_object.is_err() {
                        println!("✖ Failed to deserialize OffsetNoValidationRequestCtl");
                        return (StatusCode::BAD_REQUEST, "Failed to deserialize OffsetNoValidationRequestCtl".to_string());
                    }
                    let response_object = response_object.unwrap();
                    if response_object.response_code == "0000" {
                        let decrypted_resp = aes_manager::decrypt(&shared_key, &response_object.ctl); //.expect("Failed to decrypt response");
                        if decrypted_resp.is_err() {
                            println!("✖ Failed to decrypt OffsetNoValidationRequestCtl");
                            //println!("encrypted: {}", response_object.ctl);
                            return (StatusCode::BAD_REQUEST, "Failed to decrypt OffsetNoValidationRequestCtl".to_string());
                        }
                        let decrypted_resp = decrypted_resp.unwrap();
                        let off_resp: Result<OffsetNoValidationResponseCtl, serde_json::Error> = json_manager::to_object(&decrypted_resp); //.expect("Failed to deserialize OffsetNoValidationResponseCtl");
                        if off_resp.is_err() {
                            println!("✖ Failed to deserialize OffsetNoValidationRequestCtl");
                            return (StatusCode::BAD_REQUEST, "Failed to deserialize OffsetNoValidationRequestCtl".to_string());
                        }
                        let off_resp: OffsetNoValidationResponseCtl = off_resp.unwrap();
                        println!("off_resp: {:?}", off_resp);
                        println!("☑ Calculate offset No Validation Passed");
                        (StatusCode::OK, json_manager::to_json_str(&off_resp).unwrap())
                    } else {
                        let message = format!("failed - response code: {}\nresponse message: {}", response_object.response_code, response_object.response_message);
                        println!("{}", message);
                        (StatusCode::BAD_REQUEST, message)
                    }
                } else {
                    let message = format!("failed - response code: {}", response_result.status().as_str());
                    println!("{}", message);
                    (StatusCode::BAD_REQUEST, message)
                }
            } else {
                let message = format!("Error connecting to http://{}/api/pin-services/offset/generate/no-validation - status code: {}", SERVER_IP, response_result.status().as_str());
                println!("{}", message);
                (StatusCode::BAD_REQUEST, message)
            }
        },
        Err(error_response) => {
            let message = format!("Error: {}", error_response);
            println!("{}", message);
            (StatusCode::BAD_REQUEST, message)
        }
    }
}

async fn calculate_offset_with_validation(State(cache_admin): State<Arc<Mutex<CacheAdmin>>>, Json(ctl_test): Json<OffsetWithValidationRequestCtl>) -> (StatusCode, String){
    println!("Calculating Offset With Validation *********************************************************************************************");
    let key_id = cache_admin.lock().await.key_id.clone();
    let shared_key= cache_admin.lock().await.shared_key.clone();
    if key_id == String::new() {
        println!("✖ Please make a key exchange before");
        return (StatusCode::BAD_REQUEST, "Please make a key exchange before".to_string());
    }
    /*let ctl_test = OffsetWithValidationRequestCtl{
        current_pin: "3817".to_string(),
        pan: "5276173000442013".to_string(),
        new_pin: "4321".to_string(),
        current_offset: "7515".to_string(),
        with_pin_block: false
    };*/
    /*let ctl_test = OffsetWithValidationRequestCtl{
        current_pin: "36095DB3B02CD005".to_string(),
        pan: "5276173000442013".to_string(),
        new_pin: "D0C498EE71643E30".to_string(),
        current_offset: "5819".to_string(),
        with_pin_block: true
    };*/
    let ctl_str = json_manager::to_json_str(&ctl_test);//.expect("Failed to serialize OffsetNoValidationRequestCtl");
    if ctl_str.is_err() {
        println!("✖ Failed to serialize OffsetWithValidationRequestCtl");
        return (StatusCode::BAD_REQUEST, "Failed to serialize OffsetWithValidationRequestCtl".to_string());
    }
    let ctl_str = ctl_str.unwrap();
    let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str);//.expect("Failed to encrypt ctl_str");
    if encrypted_ctl.is_err() {
        println!("✖ Failed to encrypt OffsetWithValidationRequestCtl");
        return (StatusCode::BAD_REQUEST, "Failed to encrypt OffsetWithValidationRequestCtl".to_string());
    }
    let encrypted_ctl = encrypted_ctl.unwrap();
    let new_message = OffsetNoValidationRequest {
        key_id,
        ctl: encrypted_ctl,
    };
    let http_client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!("http://{}/api/pin-services/offset/generate/with-validation",SERVER_IP);
    let response = http_client.post(url).json(&new_message).send().await;
    match response {
        Ok(response_result) => {
            if response_result.status().is_success() {
                if response_result.status().is_success() {
                    let resp = response_result.text().await; //.expect("Can't get response text");
                    if resp.is_err() {
                        println!("✖ Can't get response text");
                        return (StatusCode::BAD_REQUEST, "Can't get response text".to_string());
                    }
                    let resp = resp.unwrap();
                    let response_object: Result<OffsetWithValidationResponse, serde_json::Error> = json_manager::to_object(&resp); //.expect("Failed to deserialize OffsetNoValidationResponse");
                    if response_object.is_err() {
                        println!("✖ Failed to deserialize OffsetNoValidationResponse");
                        return (StatusCode::BAD_REQUEST, "Failed to deserialize OffsetNoValidationResponse".to_string());
                    }
                    let response_object = response_object.unwrap();
                    if response_object.response_code == "0000" {
                        let decrypted_resp = aes_manager::decrypt(&shared_key, &response_object.ctl); //.expect("Failed to decrypt response");
                        if decrypted_resp.is_err() {
                            println!("✖ Failed to decrypt OffsetNoValidationRequestCtl");
                            return (StatusCode::BAD_REQUEST, "Failed to decrypt OffsetNoValidationRequestCtl".to_string());
                        }
                        let decrypted_resp = decrypted_resp.unwrap();
                        let off_resp: Result<OffsetWithValidationResponseCtl, serde_json::Error> = json_manager::to_object(&decrypted_resp); //.expect("Failed to deserialize OffsetNoValidationResponseCtl");
                        if off_resp.is_err() {
                            println!("✖ Failed to deserialize OffsetWithValidationResponseCtl");
                            println!("✖ OffsetWithValidationResponseCtl: {}", decrypted_resp);
                            return (StatusCode::BAD_REQUEST, "Failed to deserialize OffsetWithValidationResponseCtl".to_string());
                        }
                        let off_resp: OffsetWithValidationResponseCtl = off_resp.unwrap();
                        println!("☑ off_resp: {:?}", off_resp);
                        (StatusCode::OK, json_manager::to_json_str(&off_resp).unwrap())
                    } else {
                        let message = format!("failed - response code: {}\nresponse message: {}", response_object.response_code, response_object.response_message);
                        println!("{}", message);
                        (StatusCode::BAD_REQUEST, message)
                    }
                } else {
                    let message = format!("failed - response code: {}", response_result.status().as_str());
                    println!("{}", message);
                    (StatusCode::BAD_REQUEST, message)
                }
            } else {
                let message = format!("Error connecting to http://{}/api/pin-services/offset/generate/with-validation - status code: {}", SERVER_IP, response_result.status().as_str());
                println!("{}", message);
                (StatusCode::BAD_REQUEST, message)
            }
        },
        Err(error_response) => {
            let message = format!("Error: {}", error_response);
            println!("{}", message);
            (StatusCode::BAD_REQUEST, message)
        }
    }
}

async fn validate_pin(State(cache_admin): State<Arc<Mutex<CacheAdmin>>>, Json(ctl_test): Json<ValidationRequestCtl>) -> (StatusCode, String){
    println!("Validating Pin *****************************************************************************************************************");
    let key_id = cache_admin.lock().await.key_id.clone();
    let shared_key= cache_admin.lock().await.shared_key.clone();
    if key_id == String::new() {
        println!("✖ Please make a key exchange before");
        return (StatusCode::BAD_REQUEST, "Please make a key exchange before".to_string());
    }
    /*let ctl_test = ValidationRequestCtl{
        pin: "1234".to_string(),
        pan: "5276173000442013".to_string(),
        with_pin_block: false,
        current_offset: "5932".to_string(),
    };*/
    /*let ctl_test = ValidationRequestCtl{
        pin: "D9CD01558924302F".to_string(),
        pan: "1234567890123456".to_string(),
        with_pin_block: true,
        current_offset: "1111".to_string(),
    };*/
    let ctl_str = json_manager::to_json_str(&ctl_test);//.expect("Failed to serialize OffsetNoValidationRequestCtl");
    if ctl_str.is_err() {
        println!("✖ Failed to serialize ValidationRequestCtl");
        return (StatusCode::BAD_REQUEST, "Failed to serialize ValidationRequestCtl".to_string());
    }
    let ctl_str = ctl_str.unwrap();
    let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str);//.expect("Failed to encrypt ctl_str");
    if encrypted_ctl.is_err() {
        println!("✖ Failed to encrypt ValidationRequestCtl");
        return (StatusCode::BAD_REQUEST, "Failed to encrypt ValidationRequestCtl".to_string());
    }
    let encrypted_ctl = encrypted_ctl.unwrap();
    let new_message = ValidationRequest {
        key_id,
        ctl: encrypted_ctl,
    };
    let http_client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!("http://{}/api/pin-services/offset/validate",SERVER_IP);
    let response = http_client.post(url).json(&new_message).send().await;
    match response {
        Ok(response_result) => {
            if response_result.status().is_success() {
                if response_result.status().is_success() {
                    let resp = response_result.text().await;//.expect("Can't get response text");
                    if resp.is_err() {
                        println!("✖ Can't get response text");
                        return (StatusCode::BAD_REQUEST, "Can't get response text".to_string());
                    }
                    let resp = resp.unwrap();
                    let response_object: Result<ValidationResponse, serde_json::Error> = json_manager::to_object(&resp);//.expect("Failed to deserialize OffsetNoValidationResponse");
                    if response_object.is_err() {
                        println!("✖ Failed to deserialize OffsetNoValidationRequestCtl");
                        return (StatusCode::BAD_REQUEST, "Failed to deserialize OffsetNoValidationRequestCtl".to_string());
                    }
                    let response_object = response_object.unwrap();
                    if response_object.response_code == "0000" {
                        let decrypted_resp = aes_manager::decrypt(&shared_key, &response_object.ctl);//.expect("Failed to decrypt response");
                        if decrypted_resp.is_err() {
                            println!("✖ Failed to decrypt OffsetNoValidationRequestCtl");
                            return (StatusCode::BAD_REQUEST, "Failed to decrypt OffsetNoValidationRequestCtl".to_string());
                        }
                        let decrypted_resp = decrypted_resp.unwrap();
                        let off_resp: Result<ValidationResponseCtl, serde_json::Error> = json_manager::to_object(&decrypted_resp);//.expect("Failed to deserialize OffsetNoValidationResponseCtl");
                        if off_resp.is_err() {
                            println!("✖ Failed to deserialize OffsetNoValidationRequestCtl");
                            return (StatusCode::BAD_REQUEST, "Failed to deserialize OffsetNoValidationRequestCtl".to_string());
                        }
                        let off_resp = off_resp.unwrap();
                        println!("☑ off_resp: {:?}", off_resp);
                        (StatusCode::OK, json_manager::to_json_str(&off_resp).unwrap())
                    }else{
                        let message = format!("failed - response code: {}\nresponse message: {}", response_object.response_code, response_object.response_message);
                        println!("{}", message);
                        (StatusCode::BAD_REQUEST, message)
                    }
                }else{
                    let message = format!("failed - response code: {}", response_result.status().as_str());
                    println!("{}", message);
                    (StatusCode::BAD_REQUEST, message)
                }
            }else{
                let message = format!("Error connecting to http://{}/api/pin-services/offset/validate - status code: {}", SERVER_IP, response_result.status().as_str());
                println!("{}", message);
                (StatusCode::BAD_REQUEST, message)
            }

        },
        Err(error_response) => {
            let message = format!("Error: {}", error_response );
            println!("{}", message);
            (StatusCode::BAD_REQUEST, message)
        }
    }
}

use rpc_ecdh::key_exchange_client::KeyExchangeClient;
use rpc_ecdh::{KeyExchangeRequest, KeyExchangeResponse, PinChangeRequest, PinChangeResponse};
use rpc_ecdh::pin_change_client::PinChangeClient;

pub mod rpc_ecdh {
    tonic::include_proto!("ecdh");
}

async fn send_key_exchange_request_grpc(State(cache_admin): State<Arc<Mutex<CacheAdmin>>>) -> (StatusCode, String){
    println!("Sending key exchange request GRPC ***************************************************************************************************");
    let ecdh_service: ECDHService = ECDHService::new();
    let client_public_key_to_send = &ecdh_service.sendable_public_key;
    let client = KeyExchangeClient::connect("http://172.16.30.2:50052").await;
    match client {
        Ok(mut client) => {
            let request = tonic::Request::new(KeyExchangeRequest {
                client_pk: client_public_key_to_send.into(),
            });
            let response = client.key_exchange(request).await;
            println!("RESPONSE={:?}", response);
            match response {
                Ok(response) => {
                    let server_public_key = response.into_inner();

                    let shared_key = ecdh_service.generate_shared_key(&server_public_key.server_pk); //.expect("Failed to generate shared key");
                    if shared_key.is_err() {
                        println!("✖ Failed to generate shared key");
                        return (StatusCode::BAD_REQUEST, "Failed to generate shared key".to_string());
                    }
                    let shared_key = shared_key.unwrap();
                    println!("shared_key: {}", shared_key);
                    cache_admin.lock().await.key_id = server_public_key.key_id;
                    cache_admin.lock().await.shared_key = shared_key;
                    println!("☑ Key Generation Passed");
                    (StatusCode::OK, "Shared Key generated correctly".to_string())
                },
                Err(error_response) => {
                    let message = format!("Error: {}", error_response );
                    println!("{}", message);
                    (StatusCode::BAD_REQUEST, message)
                }
            }
        },
        Err(error_response) => {
            let message = format!("Error: {}", error_response );
            println!("{}", message);
            (StatusCode::BAD_REQUEST, message)
        }
    }
}

async fn calculate_offset_no_validation_grpc(State(cache_admin): State<Arc<Mutex<CacheAdmin>>>) -> (StatusCode, String){
    println!("Calculating Offset No-Validation Request GRPC ***************************************************************************************");
    let key_id = cache_admin.lock().await.key_id.clone();
    let shared_key= cache_admin.lock().await.shared_key.clone();
    if key_id == String::new() {
        println!("✖ Please make a key exchange before");
        return (StatusCode::BAD_REQUEST, "Please make a key exchange before".to_string());
    }
    let encrypted_pin = aes_manager::encrypt(&shared_key, "1234");
    match encrypted_pin {
        Ok(encrypted_pin) => {
            let client = PinChangeClient::connect("http://172.16.30.2:50052").await;
            match client {
                Ok(mut client) => {
                    let request = tonic::Request::new(PinChangeRequest {
                        key_id,
                        pin: encrypted_pin,
                    });
                    let response = client.pin_change(request).await;
                    println!("RESPONSE={:?}", response);
                    match response {
                        Ok(response) => {
                            let pin_change_response = response.into_inner();
                            let decrypted_pin = aes_manager::decrypt(&shared_key, &pin_change_response.offset);
                            match decrypted_pin {
                                Ok(decrypted_pin) => {
                                    println!("decrypted pin: {}", decrypted_pin);
                                    println!("☑ Pin Change Passed");
                                    (StatusCode::OK, "Pin Changed".to_string())
                                },
                                Err(error_response) => {
                                    let message = format!("Error: {}", error_response );
                                    println!("{}", message);
                                    (StatusCode::BAD_REQUEST, message)
                                }
                            }
                        },
                        Err(error_response) => {
                            let message = format!("Error: {}", error_response );
                            println!("{}", message);
                            (StatusCode::BAD_REQUEST, message)
                        }
                    }
                },
                Err(error_response) => {
                    let message = format!("Error: {}", error_response);
                    println!("{}", message);
                    (StatusCode::BAD_REQUEST, message)
                }
            }
        },
        Err(error_response) => {
            let message = format!("Error: {}", error_response );
            println!("{}", message);
            (StatusCode::BAD_REQUEST, message)
        }
    }

}

/*async fn automatic_tests(State(cache_admin): State<Arc<Mutex<CacheAdmin>>>) -> StatusCode{
    println!("Starting Automatic tests");
    let key_exchange_result = send_key_exchange_request(State::from(axum::extract::State(cache_admin.clone()))).await;
    let offset_no_validation = calculate_offset_no_validation(State::from(axum::extract::State(cache_admin.clone()))).await;
    let offset_with_validation = calculate_offset_with_validation(State::from(axum::extract::State(cache_admin.clone()))).await;
    let validate_pin  = validate_pin(State::from(axum::extract::State(cache_admin.clone()))).await;
    if(key_exchange_result == StatusCode::OK){
        println!("☑ Key exchange successful");
    }else{
        println!("✖ Key exchange failed");
    }
    if(offset_no_validation == StatusCode::OK){
        println!("☑ Offset Calculation No validation successful");
    }else{
        println!("✖ Offset Calculation No validation failed");
    }

    if(offset_with_validation == StatusCode::OK){
        println!("☑ Offset Calculation With validation successful");
    }else{
        println!("✖ Offset Calculation With validation failed");
    }
    if(validate_pin == StatusCode::OK){
        println!("☑ Pin Validation successful");
    }else{
        println!("✖ Pin Validation failed");
    }
    StatusCode::OK
}

*/

// let body = PinData {
//     new_pin: "4567".to_string(),
//     pan:"4931763066582022".to_string(),
//     with_pin_block: false
// };
// let body_str = json_manager::to_json_str(&body).expect("Failed to serialize PinData");
// let encrypted_body = aes_manager::encrypt(&shared_key, &body_str).expect("Failed to encrypt body");
// let key_id = key_exchange_result.key_id.clone();
// let new_message = RequestMessage {
//     key_id,
//     body: encrypted_body,
// };
// let response = http_client.post("http://172.16.30.2:17000/api/calculate-offset/no-validation").json(&new_message).send().await;
// match response {
//     Ok(response_result) => {
//         if(response_result.status().is_success()){
//             let resp = response_result.text().await.expect("Can't get response text");
//             println!("resp: {}", resp);
//             let decrypted_resp = aes_manager::decrypt(&shared_key, &resp).expect("Failed to decrypt body");
//             println!("decrypted_resp: {}", decrypted_resp);
//         }else{
//             let message = format!("Error connecting to http://172.16.30.2:17000/api/calculate-offset/no-validation - status code{}", response_result.status().as_str());
//             println!("{}", message);
//         }
//
//     },
//     Err(error_response) => {
//         println!("Error: {}", error_response );
//     }
// }

//test
// let ctl_test = OffsetNoValidationRequestCtl{
//     pin: "1234".to_string(),
//     pan: "1234567890123456".to_string(),
//     with_pin_block: false
// };
// let ctl_str = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("ctl_str: {}", ctl_str);
// let a = "{\"pin\":null,\"pan\":\"1234567890123456\",\"with_pin_block\":false}";
// println!("OffsetWithValidationRequestCtl ctl_str: {}", ctl_str);
// let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str).expect("Failed to encrypt OffsetNoValidationRequestCtl");
// println!("OffsetWithValidationRequestCtl encrypted_ctl: {:?}", encrypted_ctl);
//
//
// let ctl_test = OffsetNoValidationResponseCtl{
//     offset: "1234".to_string(),
// };
// let ctl_str = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("ctl_str: {}", ctl_str);
// let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str).expect("Failed to encrypt OffsetNoValidationRequestCtl");
// println!("encrypted_ctl: {:?}", encrypted_ctl);
//
// let ctl_test = OffsetWithValidationRequestCtl{
//     pan: "1234567890123456".to_string(),
//     current_pin: "1234".to_string(),
//     current_offset: "1234".to_string(),
//     new_pin: "1234".to_string(),
//     with_pin_block: false
// };
// let ctl_str = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("ctl_str: {}", ctl_str);
// let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str).expect("Failed to encrypt OffsetNoValidationRequestCtl");
// println!("encrypted_ctl: {:?}", encrypted_ctl);
//
// let ctl_test = OffsetWithValidationRequestCtl{
//     pan: "1234567890123456".to_string(),
//     current_pin: "1234".to_string(),
//     current_offset: "1234".to_string(),
//     new_pin: "1234".to_string(),
//     with_pin_block: false
// };
// let ctl_str = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("ctl_str: {}", ctl_str);
// let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str).expect("Failed to encrypt OffsetNoValidationRequestCtl");
// println!("encrypted_ctl: {:?}", encrypted_ctl);
//
//
// let ctl_test = ValidationRequestCtl{
//     pan: "1234567890123456".to_string(),
//     current_offset: "1234".to_string(),
//     pin: "1234".to_string(),
//     with_pin_block: false
// };
// let ctl_str = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("ctl_str: {}", ctl_str);
// let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str).expect("Failed to encrypt OffsetNoValidationRequestCtl");
// println!("encrypted_ctl: {:?}", encrypted_ctl);
//
// let ctl_test = ValidationResponseCtl{
//     valid_pin: true
// };
// let ctl_str = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("ctl_str: {}", ctl_str);
// let encrypted_ctl = aes_manager::encrypt(&shared_key, &ctl_str).expect("Failed to encrypt OffsetNoValidationRequestCtl");
// println!("encrypted_ctl: {:?}", encrypted_ctl);
//
// let sh_key = "6ISSFW3t1qacAdFwVOpgrIHB8itUwNavYnEDwctIJ1c=";
// println!("sh_key: {:?}", sh_key);
// let ctl_test = OffsetNoValidationResponseCtl{
//     offset: "1234".to_string(),
// };
// let pl_text = json_manager::to_json_str(&ctl_test).expect("Failed to serialize OffsetNoValidationRequestCtl");
// println!("pl_text: {:?}", pl_text);
// let enc_txt = aes_manager::encrypt(sh_key, &pl_text).expect("Failed to encrypt pl_text");
// println!("enc_txt: {:?}", enc_txt);
//
// let dec = aes_manager::decrypt(sh_key, &enc_txt).expect("Failed to decrypt enc_txt");
// println!("dec: {:?}", dec);
