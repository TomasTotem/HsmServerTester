use std::collections::HashMap;
use std::num::ParseIntError;
use crate::errors::custom_error::CustomError;

pub fn tlv_to_string(tlv_dictionary: HashMap<i32, String>) -> String{
    let mut tlv_message = String::new();
    for (key, value) in &tlv_dictionary{
        let tag = format!("{:02}", key);
        let length = format!("{:03}",value.len());
        tlv_message.push_str(&tag);
        tlv_message.push_str(&length);
        tlv_message.push_str(&value);
    }
    tlv_message
}

pub fn string_to_tlv(tlv_string: String) -> Result<HashMap<i32, String>, CustomError>{
    let mut tlv_string = tlv_string;
    let mut dictionary: HashMap<i32,String> = HashMap::new();
    while tlv_string != String::from("") {
        let key_result = tlv_string[0..2].parse::<i32>();
        match key_result {
            Ok(key) => {
                let string_length= &tlv_string[2..5];
                let length: Result<usize, ParseIntError> = string_length.parse();
                match length {
                    Ok(length) => {
                        let total_length = length + 5;
                        if(tlv_string.len() < total_length){
                            return Err(CustomError{message: "Cant get value, string too short".to_string()})
                        }
                        let value = &tlv_string[5..total_length];
                        dictionary.insert(key, value.to_string());
                        tlv_string.drain(0..total_length);
                    },
                    Err(e) => {
                        let error_message = format!("Can't parse length to i32 - error: {}",e);
                        return Err(CustomError{message: error_message})
                    }
                }
            },
            Err(e) => {
                let error_message = format!("Can't parse key to i32 - error: {}",e);
                return Err(CustomError{message: error_message})
            }
        }
    };
    Ok(dictionary)
}