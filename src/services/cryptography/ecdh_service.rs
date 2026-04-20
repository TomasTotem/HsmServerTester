use elliptic_curve::sec1::{FromEncodedPoint, ToEncodedPoint};
use p256::ecdh::EphemeralSecret;
use p256::ecdsa::signature::rand_core::OsRng;
use p256::{EncodedPoint, PublicKey};
use crate::errors::custom_error::CustomError;
use crate::managers::data::*;

pub struct ECDHService {
    private_key: elliptic_curve::ecdh::EphemeralSecret<p256::NistP256>,
    public_key: elliptic_curve::PublicKey<p256::NistP256>,
    pub sendable_public_key: String
}

impl ECDHService {
    pub fn new() -> ECDHService {
        let private_key:elliptic_curve::ecdh::EphemeralSecret<p256::NistP256>  = EphemeralSecret::random(&mut OsRng);
        let public_key:elliptic_curve::PublicKey<p256::NistP256> = PublicKey::from(&private_key);
        let public_encoded = public_key.to_encoded_point(true);
        let public_encoded = EncodedPoint::to_bytes(&public_encoded);
        let sendable_public_key: String = base_64_manager::encode_bytes_to_string(&public_encoded);
        ECDHService{
            private_key,
            public_key,
            sendable_public_key
        }
    }

    pub fn generate_shared_key(&self, rec_public_key: &str) -> Result<String, CustomError>{
        let decoded_rec_public_key = base_64_manager::decode_string_to_bytes(rec_public_key);
        match decoded_rec_public_key {
            Ok(decoded_rec_public_key) => {
                let rec_public_key_encoded_point = EncodedPoint::from_bytes(decoded_rec_public_key);
                match rec_public_key_encoded_point {
                    Ok(rec_public_key_encoded_point) => {
                        let rec_public_key = PublicKey::from_encoded_point(&rec_public_key_encoded_point);
                        match rec_public_key.into_option() {
                            Some(rec_public_key) => {
                                let shared_key = self.private_key.diffie_hellman(&rec_public_key);
                                let shared_key = shared_key.raw_secret_bytes();
                                let readable_shared_key = base_64_manager::encode_bytes_to_string(&shared_key);
                                Ok(readable_shared_key)
                            },
                            None => {
                                Err(CustomError{message:"Can't transform public key".to_string()})
                            }
                        }
                    },
                    Err(e) => {
                        let error_message = format!("Can't get point from public key: {:?}", e);
                        Err(CustomError{message: error_message})
                    }
                }

            },
            Err(_) => {
                Err(CustomError{message:"Can't decode public key".to_string()})
            }
        }
    }
}
