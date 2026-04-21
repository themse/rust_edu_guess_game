use std::{io, num::ParseIntError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GuessError {
    #[error("The guess number should be between {min} and {max}")]
    OutOfRange { value: u32, min: u32, max: u32 },

    #[error("The guess number is empty value")]
    EmptyInput,

    #[error("The guess number is invalid")]
    ParseError(#[from] ParseIntError),
}

#[derive(Debug, Error)]
pub enum GameError {
    #[error(transparent)]
    Guess(#[from] GuessError),

    #[error(transparent)]
    Io(#[from] io::Error),
}
