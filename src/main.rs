mod domains;

use crate::domains::{Game, GameError, GuessNumber};
use rand::random_range;

fn main() -> Result<(), GameError> {
    let (min, max) = (1, 100);
    let actual_number = random_range(min..=max);
    let actual_number = GuessNumber::new(actual_number, min, max)?;

    let game = Game::builder()
        .min(min)
        .max(max)
        .attempts(Some(3))
        .build(actual_number);

    game.play()?;

    Ok(())
}
