use std::io::{self, Write};

use crate::{card::Rank, deck::Deck, settings};

#[derive(Debug)]
struct Player {
    score: i32,
}

#[derive(Debug)]
pub struct BlackJack {
    player: Player,
    dealer: Player,
    deck: Deck,
}

impl BlackJack {
    pub fn new() -> Self {
        let mut deck = Deck::new();
        deck.shuffle();

        let score = 0;
        let player = Player { score };
        let dealer = Player { score };

        Self {
            player,
            dealer,
            deck,
        }
    }

    pub fn play(&mut self) {
        let card = self.deck.deal_card();
        self.dealer.score += card.value();
        println!("The dealer is showing {} ({})", card, self.dealer.score);

        let card = self.deck.deal_card();
        let card2 = self.deck.deal_card();
        self.player.score += card.value() + card2.value();
        println!("You are showing {} {} ({})", card, card2, self.player.score);

        let player_bust = self.player_turn();
        if player_bust {
            println!("You lose!");
            return;
        }

        let dealer_bust = self.dealer_turn();

        if self.player.score > self.dealer.score || dealer_bust {
            println!("You win!");
        } else {
            println!("You lose!");
        }
    }

    fn player_turn(&mut self) -> bool {
        let mut input = "h".to_string();
        while input != "s" && self.player.score < settings::BUST {
            print!("(h) to hit, or (s) to stand: ");
            io::stdout().flush().unwrap();

            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            input = input.trim().to_string();

            if input != "h" {
                continue;
            }

            let card = self.deck.deal_card();
            self.player.score += card.value();

            if card.rank == Rank::Ace && self.player.score > settings::BUST {
                self.player.score -= 10;
            }

            println!(
                "You were dealt {}.  You now have: {}",
                card, self.player.score
            );
        }

        if self.player.score > settings::BUST {
            println!("You went bust!");
            return true;
        }

        return false;
    }

    fn dealer_turn(&mut self) -> bool {
        while self.dealer.score < settings::STOP_DRAW {
            let card = self.deck.deal_card();
            self.dealer.score += card.value();

            if card.rank == Rank::Ace && self.dealer.score > settings::BUST {
                self.dealer.score -= 10;
            }

            println!(
                "The dealer flips a {}.  They now have: {}",
                card, self.dealer.score
            );
        }

        if self.dealer.score > settings::BUST {
            println!("The dealer went bust!");
            return true;
        }

        return false;
    }
}
