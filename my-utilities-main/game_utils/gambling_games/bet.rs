use crate::utils;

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
