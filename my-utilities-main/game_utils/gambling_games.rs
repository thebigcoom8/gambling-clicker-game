#![allow(dead_code)]

use crate::utils;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouletteBet {
    Red,
    Black,
    Green,
    Number(u64),
}

impl RouletteBet {
    pub fn label(self) -> String {
        match self {
            Self::Red => "Red".to_string(),
            Self::Black => "Black".to_string(),
            Self::Green => "Green".to_string(),
            Self::Number(number) => format!("Number {number}"),
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Red => Self::Black,
            Self::Black => Self::Green,
            Self::Green => Self::Number(0),
            Self::Number(number) if number < 37 => Self::Number(number + 1),
            Self::Number(_) => Self::Red,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Self::Red => Self::Number(37),
            Self::Black => Self::Red,
            Self::Green => Self::Black,
            Self::Number(0) => Self::Green,
            Self::Number(number) => Self::Number(number - 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoinSide {
    Heads,
    Tails,
}

impl CoinSide {
    pub fn label(self) -> &'static str {
        match self {
            Self::Heads => "Heads",
            Self::Tails => "Tails",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Heads => Self::Tails,
            Self::Tails => Self::Heads,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrapsResult {
    pub rolls: Vec<u64>,
    pub point: u64,
    pub won: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouletteResult {
    pub wheel: u64,
    pub red: bool,
    pub green: bool,
}

impl RouletteResult {
    pub fn shown(self) -> String {
        if self.wheel == 37 {
            "00".to_string()
        } else {
            self.wheel.to_string()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlackjackHand {
    pub player: Vec<u64>,
    pub dealer: Vec<u64>,
    pub bet: u64,
    pub finished: bool,
}

pub fn bet(mut points: u64) -> (u64, u64) {
    println!("make a bet: ");
    let mut bet = utils::read_num();

    while bet > points {
        println!("bet invalid\nnew bet:");
        bet = utils::read_num();
    }
    points -= bet;
    (points, bet)
}

pub fn spin() -> [u64; 3] {
    let middle_row = slot_spin();
    for row in 0..3 {
        print!("{}", if row == 1 { "-> " } else { "   " });

        for col in 0..3 {
            let num = if row == 1 {
                middle_row[col]
            } else {
                (utils::random_u64() % 7) + 1
            };
            print!("[{}] ", num);
        }
        println!();
    }

    middle_row
}

pub fn slot_spin() -> [u64; 3] {
    [
        (utils::random_u64() % 7) + 1,
        (utils::random_u64() % 7) + 1,
        (utils::random_u64() % 7) + 1,
    ]
}

pub fn slot_payout(result: [u64; 3], wager: u64) -> u64 {
    if result[0] == result[1] && result[1] == result[2] {
        wager.saturating_mul(10)
    } else if (result[0] == result[1] && result[0] >= 5)
        || (result[0] == result[2] && result[0] >= 5)
        || (result[1] == result[2] && result[1] >= 5)
    {
        wager.saturating_mul(2)
    } else {
        0
    }
}

pub fn play_craps() -> CrapsResult {
    let mut rolls = Vec::new();
    let first = die_roll();
    let second = die_roll();
    rolls.push(first + second);
    let point = first + second;

    if point == 7 || point == 11 {
        return CrapsResult {
            rolls,
            point,
            won: true,
        };
    }
    if point == 2 || point == 3 || point == 12 {
        return CrapsResult {
            rolls,
            point,
            won: false,
        };
    }

    for _ in 0..8 {
        let reroll = die_roll() + die_roll();
        rolls.push(reroll);
        if reroll == point {
            return CrapsResult {
                rolls,
                point,
                won: true,
            };
        }
        if reroll == 7 {
            break;
        }
    }

    CrapsResult {
        rolls,
        point,
        won: false,
    }
}

pub fn craps_payout(result: &CrapsResult, wager: u64) -> u64 {
    if result.won {
        wager.saturating_mul(2)
    } else {
        0
    }
}

pub fn die_roll() -> u64 {
    (utils::random_u64() % 6) + 1
}

pub fn roulette_spin() -> RouletteResult {
    let wheel = utils::random_u64() % 38;
    let red = matches!(
        wheel,
        1 | 3 | 5 | 7 | 9 | 12 | 14 | 16 | 18 | 19 | 21 | 23 | 25 | 27 | 30 | 32 | 34 | 36
    );
    RouletteResult {
        wheel,
        red,
        green: wheel == 0 || wheel == 37,
    }
}

pub fn roulette_won(result: RouletteResult, bet: RouletteBet) -> bool {
    match bet {
        RouletteBet::Red => !result.green && result.red,
        RouletteBet::Black => !result.green && !result.red,
        RouletteBet::Green => result.green,
        RouletteBet::Number(number) => result.wheel == number,
    }
}

pub fn roulette_payout(result: RouletteResult, bet: RouletteBet, wager: u64) -> u64 {
    if !roulette_won(result, bet) {
        return 0;
    }
    match bet {
        RouletteBet::Red | RouletteBet::Black => wager.saturating_mul(2),
        RouletteBet::Green => wager.saturating_mul(18),
        RouletteBet::Number(_) => wager.saturating_mul(36),
    }
}

pub fn coin_flip(side: CoinSide) -> (bool, bool) {
    let heads = utils::random_u64() % 2 == 0;
    (heads, heads == (side == CoinSide::Heads))
}

pub fn coin_flip_payout(won: bool, wager: u64) -> u64 {
    if won {
        wager.saturating_mul(2)
    } else {
        0
    }
}

pub fn number_game(guess: u64) -> (u64, bool) {
    let answer = (utils::random_u64() % 10) + 1;
    (answer, guess == answer)
}

pub fn number_game_payout(won: bool, wager: u64) -> u64 {
    if won {
        wager.saturating_mul(3)
    } else {
        0
    }
}

pub fn draw_card_rank() -> u64 {
    (utils::random_u64() % 13) + 1
}

pub fn blackjack_score(cards: &[u64]) -> u64 {
    let mut score = 0;
    let mut aces = 0;
    for &rank in cards {
        if rank == 1 {
            score += 11;
            aces += 1;
        } else if rank >= 10 {
            score += 10;
        } else {
            score += rank;
        }
    }
    while score > 21 && aces > 0 {
        score -= 10;
        aces -= 1;
    }
    score
}

pub fn start_blackjack(bet: u64) -> BlackjackHand {
    BlackjackHand {
        player: vec![draw_card_rank(), draw_card_rank()],
        dealer: vec![draw_card_rank(), draw_card_rank()],
        bet,
        finished: false,
    }
}

pub fn blackjack_hit(hand: &mut BlackjackHand) {
    if hand.finished {
        return;
    }
    hand.player.push(draw_card_rank());
    if blackjack_score(&hand.player) >= 21 {
        hand.finished = true;
    }
}

pub fn blackjack_stand(hand: &mut BlackjackHand) -> u64 {
    if hand.finished {
        return 0;
    }
    while blackjack_score(&hand.dealer) < 17 {
        hand.dealer.push(draw_card_rank());
    }
    hand.finished = true;
    blackjack_payout(hand)
}

pub fn blackjack_payout(hand: &BlackjackHand) -> u64 {
    let player_score = blackjack_score(&hand.player);
    let dealer_score = blackjack_score(&hand.dealer);
    if player_score > 21 {
        0
    } else if dealer_score > 21 {
        hand.bet.saturating_mul(3)
    } else if player_score > dealer_score {
        hand.bet.saturating_mul(2)
    } else if player_score == dealer_score {
        hand.bet
    } else {
        0
    }
}

pub fn random_game() -> u64 {
    utils::random_u64() % 6
}

#[cfg(test)]
mod tests {
    use super::{blackjack_payout, blackjack_score, slot_payout, CrapsResult};

    #[test]
    fn slot_results_follow_the_casino_payouts() {
        assert_eq!(slot_payout([7, 7, 7], 10), 100);
        assert_eq!(slot_payout([5, 5, 2], 10), 20);
        assert_eq!(slot_payout([3, 3, 2], 10), 0);
    }

    #[test]
    fn blackjack_scores_and_payouts_work() {
        assert_eq!(blackjack_score(&[1, 13, 9]), 20);
        assert_eq!(
            blackjack_payout(&super::BlackjackHand {
                player: vec![10, 9],
                dealer: vec![10, 8],
                bet: 10,
                finished: true,
            }),
            20
        );
    }

    #[test]
    fn craps_result_uses_the_requested_wager() {
        let result = CrapsResult {
            rolls: vec![7],
            point: 7,
            won: true,
        };
        assert_eq!(super::craps_payout(&result, 10), 20);
    }
}
