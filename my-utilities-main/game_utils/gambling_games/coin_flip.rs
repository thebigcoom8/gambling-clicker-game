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

pub fn coin_flip(side: CoinSide) -> (bool, bool) {
    let heads = crate::utils::random_u64() % 2 == 0;
    (heads, heads == (side == CoinSide::Heads))
}

pub fn coin_flip_payout(won: bool, wager: u64) -> u64 {
    if won {
        wager.saturating_mul(2)
    } else {
        0
    }
}
