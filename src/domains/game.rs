use crate::domains::error::GameError;
use crate::domains::guess_number::GuessNumber;
use std::io;

pub struct GameBuilder {
    attempts: Option<u32>,
    min: u32,
    max: u32,
}

impl GameBuilder {
    pub fn attempts(mut self, attempts: Option<u32>) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn min(mut self, min: u32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    pub fn build(self, actual_number: GuessNumber) -> Game {
        Game {
            actual_number,
            attempts: self.attempts,
            min: self.min,
            max: self.max,
        }
    }
}

impl Default for GameBuilder {
    fn default() -> Self {
        Self {
            attempts: Some(3),
            min: 1,
            max: 100,
        }
    }
}

#[derive(Debug)]
pub struct Game {
    actual_number: GuessNumber,
    attempts: Option<u32>,
    min: u32,
    max: u32,
}

impl Game {
    pub fn builder() -> GameBuilder {
        GameBuilder::default()
    }

    pub fn play(&self) -> Result<(), GameError> {
        println!("Let's start the battle!");

        let mut remaining = self.attempts;

        let mut buffer = String::new();
        let stdin = io::stdin();

        loop {
            remaining = remaining.map(|count| count - 1);

            buffer.clear();
            stdin.read_line(&mut buffer)?;

            let guess_number = GuessNumber::try_from_input(&buffer, self.min, self.max)?;

            match guess_number.cmp(&self.actual_number) {
                std::cmp::Ordering::Less => println!("The actual number is greater"),
                std::cmp::Ordering::Greater => println!("The actual number is smaller"),
                std::cmp::Ordering::Equal => {
                    println!("You won!");
                    break;
                }
            };

            match remaining {
                Some(0) => {
                    println!("You lose. The answer is: {}", self.actual_number);
                    break;
                }
                _ => println!("Try again"),
            }
        }

        Ok(())
    }
}
