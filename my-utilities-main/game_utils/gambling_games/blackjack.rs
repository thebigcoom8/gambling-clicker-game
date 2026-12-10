use crate::utils;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlackjackHand {
    pub player: Vec<u64>,
    pub split_player: Option<Vec<u64>>,
    pub dealer: Vec<u64>,
    pub bet: u64,
    pub split_bet: Option<u64>,
    pub active_hand: usize,
    pub finished_hands: [bool; 2],
    pub split_allowed: bool,
    pub finished: bool,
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
        split_player: None,
        dealer: vec![draw_card_rank(), draw_card_rank()],
        bet,
        split_bet: None,
        active_hand: 0,
        finished_hands: [false, false],
        split_allowed: true,
        finished: false,
    }
}

pub fn blackjack_hit(hand: &mut BlackjackHand) {
    blackjack_hit_with_card(hand, draw_card_rank());
}

fn blackjack_hit_with_card(hand: &mut BlackjackHand, card: u64) {
    if hand.finished || hand.finished_hands[hand.active_hand] {
        return;
    }
    hand.split_allowed = false;
    let player = if hand.active_hand == 1 {
        hand.split_player
            .as_mut()
            .expect("active split hand exists")
    } else {
        &mut hand.player
    };
    player.push(card);
    if blackjack_score(player) >= 21 {
        hand.finished_hands[hand.active_hand] = true;
    }
}

pub fn blackjack_can_split(hand: &BlackjackHand) -> bool {
    if hand.finished || !hand.split_allowed || hand.split_player.is_some() || hand.player.len() != 2
    {
        return false;
    }
    let card_value = |rank: u64| if rank >= 10 { 10 } else { rank };
    card_value(hand.player[0]) == card_value(hand.player[1])
}

pub fn blackjack_split(hand: &mut BlackjackHand) -> bool {
    if !blackjack_can_split(hand) {
        return false;
    }
    let second_card = hand.player.pop().expect("splittable hand has two cards");
    hand.split_player = Some(vec![second_card, draw_card_rank()]);
    hand.player.push(draw_card_rank());
    hand.split_bet = Some(hand.bet);
    hand.split_allowed = false;
    hand.finished_hands = [
        blackjack_score(&hand.player) >= 21,
        blackjack_score(hand.split_player.as_ref().expect("split hand exists")) >= 21,
    ];
    hand.active_hand = usize::from(hand.finished_hands[0]);
    true
}

pub fn blackjack_stand(hand: &mut BlackjackHand) -> u64 {
    if hand.finished {
        return 0;
    }
    hand.split_allowed = false;
    hand.finished_hands[hand.active_hand] = true;
    let hand_count = if hand.split_player.is_some() { 2 } else { 1 };
    if let Some(next_hand) = (0..hand_count).find(|&index| !hand.finished_hands[index]) {
        hand.active_hand = next_hand;
        return 0;
    }
    while blackjack_score(&hand.dealer) < 17 {
        hand.dealer.push(draw_card_rank());
    }
    hand.finished = true;
    blackjack_payout(hand)
}

pub fn blackjack_payout(hand: &BlackjackHand) -> u64 {
    let dealer_score = blackjack_score(&hand.dealer);
    let payout = blackjack_hand_payout(&hand.player, dealer_score, hand.bet);
    if let Some(split_player) = hand.split_player.as_deref() {
        payout.saturating_add(blackjack_hand_payout(
            split_player,
            dealer_score,
            hand.split_bet.unwrap_or(hand.bet),
        ))
    } else {
        payout
    }
}

fn blackjack_hand_payout(player: &[u64], dealer_score: u64, bet: u64) -> u64 {
    let player_score = blackjack_score(player);
    if player_score > 21 {
        0
    } else if dealer_score > 21 {
        bet.saturating_mul(3)
    } else if player_score > dealer_score {
        bet.saturating_mul(2)
    } else if player_score == dealer_score {
        bet
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{
        blackjack_can_split, blackjack_hit_with_card, blackjack_payout, blackjack_score,
        blackjack_split, blackjack_stand, BlackjackHand,
    };

    #[test]
    fn blackjack_scores_and_payouts_work() {
        assert_eq!(blackjack_score(&[1, 13, 9]), 20);
        assert_eq!(
            blackjack_payout(&BlackjackHand {
                player: vec![10, 9],
                split_player: None,
                dealer: vec![10, 8],
                bet: 10,
                split_bet: None,
                active_hand: 0,
                finished_hands: [false, false],
                split_allowed: true,
                finished: true,
            }),
            20
        );
    }

    #[test]
    fn hitting_21_resolves_against_the_dealer_and_pays() {
        let mut hand = BlackjackHand {
            player: vec![10, 10],
            split_player: None,
            dealer: vec![10, 7],
            bet: 10,
            split_bet: None,
            active_hand: 0,
            finished_hands: [false, false],
            split_allowed: true,
            finished: false,
        };

        blackjack_hit_with_card(&mut hand, 1);
        assert_eq!(blackjack_score(&hand.player), 21);
        assert_eq!(blackjack_stand(&mut hand), 20);
        assert!(hand.finished);
    }

    #[test]
    fn matching_cards_can_be_split_into_two_wagered_hands() {
        let mut hand = BlackjackHand {
            player: vec![8, 8],
            split_player: None,
            dealer: vec![10, 7],
            bet: 10,
            split_bet: None,
            active_hand: 0,
            finished_hands: [false, false],
            split_allowed: true,
            finished: false,
        };

        assert!(blackjack_can_split(&hand));
        assert!(blackjack_split(&mut hand));
        assert_eq!(hand.player.len(), 2);
        assert_eq!(hand.split_player.as_ref().unwrap().len(), 2);
        assert_eq!(hand.split_bet, Some(10));
        assert!(!blackjack_can_split(&hand));
    }

    #[test]
    fn split_hands_pay_out_independently() {
        let hand = BlackjackHand {
            player: vec![10, 8],
            split_player: Some(vec![9, 8]),
            dealer: vec![10, 7],
            bet: 10,
            split_bet: Some(10),
            active_hand: 0,
            finished_hands: [true, true],
            split_allowed: false,
            finished: true,
        };

        assert_eq!(blackjack_payout(&hand), 30);
    }
}
