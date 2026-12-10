#![allow(dead_code)]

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

pub fn spin() -> [u64; 3] {
    let high = 7;
    let mut middle_row = [0; 3];

    for row in 0..3 {
        print!("{}", if row == 1 { "-> " } else { "   " });

        for col in 0..3 {
            let num = (utils::random_u64() % high) + 1;
            print!("[{}] ", num);
            if row == 1 {
                middle_row[col] = num;
            }
        }
        println!();
    }

    middle_row
}
