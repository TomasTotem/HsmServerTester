use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub struct CustomError {
    pub(crate) message: String,
}

impl Display for CustomError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Error for CustomError {}