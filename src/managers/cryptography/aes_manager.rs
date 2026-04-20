use std::error::Error;
use std::fmt::{Display, Formatter};
use aes::{Aes256};
use aes::cipher::block_padding::Pkcs7;
use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockEncryptMut, BlockDecryptMut, KeyInit, KeyIvInit};
use base64::DecodeError;
use cbc::{Decryptor, Encryptor};
use crate::managers::cryptography::*;
use crate::managers::data::*;
use crate::errors::custom_error::CustomError;
type Aes256CbcEnc = Encryptor<Aes256>;
type Aes256CbcDec = Decryptor<Aes256>;
fn aes256_cbc_encrypt(plaintext: &[u8], key: &[u8; 32], iv: &[u8; 16]) -> Vec<u8> {
    let key = GenericArray::from_slice(key);
    let iv = GenericArray::from_slice(iv);

    let mut encryptor = Aes256CbcEnc::new(key, iv);

    let block_size = 16;
    let padded_len = (plaintext.len() + block_size - 1) / block_size * block_size;
    let mut buffer = vec![0u8; padded_len + block_size];

    buffer[..plaintext.len()].copy_from_slice(plaintext);

    let pos = plaintext.len();
    let ct = encryptor.encrypt_padded_mut::<Pkcs7>(&mut buffer, pos).expect("Encryption failed");

    ct.to_vec()
}

fn aes256_cbc_decrypt(ciphertext: &[u8], key: &[u8; 32], iv: &[u8; 16]) -> Result<Vec<u8>, String> {
    let key = GenericArray::from_slice(key);
    let iv = GenericArray::from_slice(iv);

    // Create decryptor
    let mut decryptor = Aes256CbcDec::new(key, iv);

    // Create a mutable copy of the ciphertext
    let mut buffer = ciphertext.to_vec();

    // Decrypt in-place with PKCS7 padding
    decryptor.decrypt_padded_mut::<Pkcs7>(&mut buffer)
        .map(|pt| pt.to_vec())
        .map_err(|e| format!("Decryption failed: {}", e))
}

pub fn encrypt(key: &str, plain_text: &str) -> Result<String, CustomError> {
    let key_bytes = base_64_manager::decode_string_to_bytes(key);
    match key_bytes {
        Ok(key_bytes) => {
            let key_bytes:Result<[u8; 32],Vec<u8>> = key_bytes.try_into();
            match key_bytes {
                Ok(key_bytes) => {
                    let iv = generate_new_vector();
                    //let plain_text_encoded = base_64_manager::encode_string_to_string(plain_text);
                    //let plain_text_encoded_bytes = plain_text_encoded.as_bytes();
                    let plain_text_encoded_bytes = plain_text.as_bytes();
                    let iv_bytes: Result<[u8; 16],Vec<u8>> = iv.try_into();
                    match iv_bytes {
                        Ok(iv_bytes) => {
                            let encrypted_bytes = aes256_cbc_encrypt(plain_text_encoded_bytes, &key_bytes, &iv_bytes);
                            let encrypted_message = base_64_manager::encode_bytes_to_string(&encrypted_bytes);
                            let mut complete_encrypted = base_64_manager::encode_bytes_to_string(&iv_bytes);
                            //println!("vect: {}",complete_encrypted);
                            complete_encrypted.push_str(&encrypted_message);
                            Ok(complete_encrypted)
                        },
                        Err(e) =>{
                            Err(CustomError{message:"Vector must be exactly 16 bytes".to_string()})
                        }
                    }
                },
                Err(e) => {
                    Err(CustomError{message:"Key must be exactly 32 bytes".to_string()})
                }
            }
        },
        Err(e) => {
            Err(CustomError{message:"Can't decode encryption key".to_string()})
        }
    }
}

pub fn decrypt(key: &str, encrypted_message: &str) -> Result<String, CustomError>{
    let key_bytes: Result<Vec<u8>, CustomError > = base_64_manager::decode_string_to_bytes(key);
    match key_bytes {
        Ok(key_bytes) => {
            let key_bytes:Result<[u8; 32],Vec<u8>> = key_bytes.try_into();
            match key_bytes {
                Ok(key_bytes) => {
                    if(encrypted_message.len() < 24){
                        return Err(CustomError{message:"Invalid encrypted message".to_string()});
                    }
                    let iv = &encrypted_message[0..24];
                    let iv_bytes = base_64_manager::decode_string_to_bytes(iv);
                    match iv_bytes {
                        Ok(iv_bytes) => {
                            let iv_bytes: Result<[u8; 16],Vec<u8>> = iv_bytes.try_into();
                            match iv_bytes {
                                Ok(iv_bytes) => {
                                    let encrypted_message = &encrypted_message[24..];
                                    let encrypted_bytes = base_64_manager::decode_string_to_bytes(encrypted_message);
                                    match encrypted_bytes {
                                        Ok(encrypted_bytes) => {
                                            let decrypted_message = aes256_cbc_decrypt(&encrypted_bytes, &key_bytes, &iv_bytes).expect("Decryption failed");
                                            let decoded_message = String::from_utf8(decrypted_message);
                                            match decoded_message {
                                                Ok(decoded_message) => {
                                                    Ok(decoded_message)
                                                    // let message = base_64_manager::decode_string_to_string(&decoded_message);
                                                    // match message {
                                                    //     Ok(message) => {
                                                    //         Ok(message)
                                                    //     },
                                                    //     Err(e) => {
                                                    //         let error_message = format!("Base 64 error: {}",e.message);
                                                    //         Err(CustomError { message: error_message })
                                                    //     }
                                                    // }
                                                },
                                                Err(e) => {
                                                    Err(CustomError { message: "Invalid message utf8 codification".to_string() })
                                                }
                                            }
                                        },
                                        Err(e) => {
                                            Err(CustomError { message: "Invalid encrypted message codification".to_string() })
                                        }
                                    }
                                },
                                Err(e) => {
                                    Err(CustomError{message:"IV must be exactly 16 bytes".to_string()})
                                }
                            }
                        },
                        Err(e) => {
                            Err(CustomError{message:"Can't decode encryption iv".to_string()})
                        }
                    }
                },
                Err(e) => {
                    Err(CustomError{message:"Key must be exactly 32 bytes".to_string()})
                }
            }
        },
        Err(e) => {
            Err(CustomError{message:"Can't decode encryption key".to_string()})
        }
    }
}

pub fn generate_new_key() -> String{
    let bytes = random_manager::generate_random_vector(32);
    base_64_manager::encode_bytes_to_string(&bytes)
}

fn generate_new_vector() -> Vec<u8>{
    random_manager::generate_random_vector(16)
}

