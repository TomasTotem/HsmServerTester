use serde::de::DeserializeOwned;
use serde::Serialize;

pub fn to_object<T>(input_string: &str) -> Result<T, serde_json::Error>
where
    T: DeserializeOwned,
{
    serde_json::from_str(input_string)
}

pub fn to_json_str<T>(value: &T) -> Result<String, serde_json::Error>
where
    T: Serialize,
{
    serde_json::to_string(value)
}