use crate::domains::GuessError;
use std::{fmt::Display, str::FromStr};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GuessNumber(u32);

impl GuessNumber {
    pub fn new(value: u32, min: u32, max: u32) -> Result<Self, GuessError> {
        if value < min || value > max {
            return Err(GuessError::OutOfRange { value, min, max });
        }

        Ok(Self(value))
    }

    pub fn try_from_input(value: &str, min: u32, max: u32) -> Result<Self, GuessError> {
        let value = Self::from_str(value)?;
        let value = Self::new(value.0, min, max)?;

        Ok(value)
    }
}

impl Display for GuessNumber {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl FromStr for GuessNumber {
    type Err = GuessError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();

        if value.is_empty() {
            return Err(GuessError::EmptyInput);
        }

        let value: u32 = value.parse()?;
        Ok(Self(value))
    }
}
