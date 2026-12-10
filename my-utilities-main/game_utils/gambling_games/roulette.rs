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

pub fn roulette_spin() -> RouletteResult {
    let wheel = crate::utils::random_u64() % 38;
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
