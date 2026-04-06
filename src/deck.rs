use rand::{rngs::ThreadRng, seq::SliceRandom};

use crate::card::{Card, Rank, Suit};

#[derive(Debug)]
pub struct Deck {
    cards: Vec<Card>,
    next_card: usize,
    rng: ThreadRng,
}

impl Deck {
    pub fn new() -> Self {
        let cards: Vec<Card> = Suit::ALL
            .iter()
            .flat_map(|&suit| Rank::ALL.iter().map(move |&rank| Card { rank, suit }))
            .collect();
        let next_card = 0;
        let rng = rand::rng();

        Self {
            cards,
            next_card,
            rng,
        }
    }

    pub fn deal_card(&mut self) -> Card {
        let next_card = self.next_card;
        self.next_card += 1;
        self.cards[next_card]
    }

    pub fn shuffle(&mut self) {
        self.cards.shuffle(&mut self.rng);
        self.next_card = 0;
    }
}
