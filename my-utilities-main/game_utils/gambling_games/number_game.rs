pub fn number_game(guess: u64) -> (u64, bool) {
    let answer = (crate::utils::random_u64() % 10) + 1;
    (answer, guess == answer)
}

pub fn number_game_payout(won: bool, wager: u64) -> u64 {
    if won {
        wager.saturating_mul(3)
    } else {
        0
    }
}
