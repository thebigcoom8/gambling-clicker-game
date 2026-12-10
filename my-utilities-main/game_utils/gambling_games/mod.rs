#![allow(dead_code)]

mod bet;
mod blackjack;
mod coin_flip;
mod craps;
mod number_game;
mod random_game;
mod roulette;
mod slots;

pub use bet::bet;
pub use blackjack::{
    blackjack_can_split, blackjack_hit, blackjack_payout, blackjack_score, blackjack_split,
    blackjack_stand, draw_card_rank, start_blackjack, BlackjackHand,
};
pub use coin_flip::{coin_flip, coin_flip_payout, CoinSide};
pub use craps::{craps_payout, die_roll, play_craps, CrapsResult};
pub use number_game::{number_game, number_game_payout};
pub use random_game::random_game;
pub use roulette::{roulette_payout, roulette_spin, roulette_won, RouletteBet, RouletteResult};
pub use slots::{slot_payout, slot_spin, spin};
