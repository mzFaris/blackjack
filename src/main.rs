use crate::blackjack::BlackJack;

pub mod blackjack;
pub mod card;
pub mod deck;
pub mod settings;

fn main() {
    let mut game = BlackJack::new();
    game.play();
}
