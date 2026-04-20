use base64::{prelude::BASE64_STANDARD, DecodeError, Engine};
use crate::errors::custom_error::CustomError;

pub fn encode_bytes_to_string(item_to_convert: &[u8]) -> String{
    let base_64_string = BASE64_STANDARD.encode(item_to_convert);
    //let url_safe_string = base_64_string.trim_end_matches('=');
    //let url_safe_string = url_safe_string.replace("+", "-");
    //let url_safe_string= url_safe_string.replace("/", "_");
    //url_safe_string
    base_64_string
}

pub fn encode_string_to_string(item_to_convert: &str) -> String{
    encode_bytes_to_string(item_to_convert.as_bytes())
}

pub fn decode_string_to_bytes(base64_string: &str) -> Result<Vec<u8>, CustomError>{
    // let url_safe_string= url_safe_string.replace("-", "+");
    // let mut url_safe_string= url_safe_string.replace("_", "/");
    // if (url_safe_string.len()%4)!=0 && (url_safe_string.len()%4)!=1{
    //     if (url_safe_string.len()%4) == 2{
    //         url_safe_string.push_str("==");
    //     } else if (url_safe_string.len()%4) == 3 {
    //         url_safe_string.push_str("=");
    //     }
    // }
    let decoded_message = BASE64_STANDARD.decode(base64_string);
    match decoded_message {
        Ok(decoded_message) => {
            Ok(decoded_message)
        },
        Err(_) =>{
            Err(CustomError{ message: "Invalid base64 message".to_string()})
        }
    }
}

pub fn decode_string_to_string(item_to_convert: &str) -> Result<String, CustomError>{
    let bytes = decode_string_to_bytes(item_to_convert);
    match bytes {
        Ok(bytes) => {
            let message = String::from_utf8(bytes);
            match message {
                Ok(message) => {
                    Ok(message)
                },
                Err(_) => {
                    Err(CustomError{ message: "Invalid utf8 codification".to_string()})
                }
            }
        },
        Err(e) => {
            Err(e)
        }
    }
}