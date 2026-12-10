# my-utilities

A small collection of reusable Rust utilities and game logic. The Rust library
root is `lib.rs`; its crate name depends on how you build or package it.

## Using the library

The examples assume the crate is named `my_utilities`. Replace that name with
your crate's name.

```rust
use my_utilities::utils;

fn main() -> std::io::Result<()> {
    let name = utils::prompt("What is your name? ")?;
    utils::save_file("name.txt", &name)?;

    let saved_name = utils::read_file("name.txt")?;
    println!("Saved name: {saved_name}");
    Ok(())
}
```

Functions returning `io::Result` report errors to the caller. Use `?` to
propagate an error or handle it with `match`.

## General utilities

These functions are available under `utils::`.

| Function | What it does |
| --- | --- |
| `random_u64() -> u64` | Generates a `u64` using Rust's randomized `RandomState` hasher. Not for cryptographic use. |
| `read_num() -> u64` | Reads until input parses as a `u64`. Panics if standard input fails. |
| `read_line() -> String` | Reads one line and trims surrounding whitespace. Panics if standard input fails. |
| `answer() -> String` | Reads a line and returns its first lowercased character, or an empty string for empty input. |
| `prompt(message) -> io::Result<String>` | Prints and flushes a prompt, then reads a trimmed line. |
| `read_value::<T>() -> io::Result<T>` | Reads until the input parses as `T`. Example: `let age: u32 = utils::read_value()?;` |
| `confirm(message) -> io::Result<bool>` | Repeats a yes/no prompt and returns the answer. |
| `read_file(path) -> io::Result<String>` | Reads a UTF-8 text file. |
| `save_file(name, contents) -> io::Result<()>` | Writes text to a file, replacing its contents if it exists. |
| `append_file(path, contents) -> io::Result<()>` | Appends text to a file, creating it if needed. |

## Clicker game

The clicker game logic is in `game_utils::clicker_game`. It provides a
`ClickerGame` state object instead of React state or browser `localStorage`.
The calling app is responsible for drawing the UI, scheduling ticks, and
persisting any game data it needs. The included terminal app automatically
saves progress and loads it on startup. Its save file is stored under
`$XDG_DATA_HOME/my-utilities/save.json`, `%APPDATA%/my-utilities/save.json`,
or `$HOME/.local/share/my-utilities/save.json`, depending on the platform.
`reset_save()` resets the in-memory game state; the terminal app then saves
that reset state automatically.

```rust
use my_utilities::game_utils::clicker_game::{ClickerGame, UpgradeKind};

fn main() {
    let mut game = ClickerGame::new();
    let gained = game.handle_click();
    println!("Gained {gained}; total: {}", game.count);

    if game.buy_upgrade(UpgradeKind::Power) {
        println!("Bought the power upgrade");
    }
}
```

### Clicker functions and methods

| Function or method | What it does |
| --- | --- |
| `points_for(earned)` | Calculates rebirth points from lifetime reacts: `floor(sqrt(earned / 10000))`. |
| `upgrade_definition(kind)` | Returns labels, cost, growth, and starting level for a regular upgrade. |
| `rebirth_upgrade_definition(kind)` | Returns the same information for a rebirth upgrade, including any level cap. |
| `format_upgrade_level(kind, level)` | Formats the displayed level for a regular upgrade. |
| `format_rebirth_upgrade_level(kind, level)` | Formats the displayed level/effect for a rebirth upgrade. |
| `ClickerGame::new()` / `Default` | Creates a game with the initial balances and upgrades. |
| `upgrade(kind)` / `rebirth_upgrade(kind)` | Gets the state (level and cost) of an upgrade. |
| `click_value()` | Calculates reacts earned per click, including multipliers. |
| `handle_click()` | Records a manual click and adds its reacts to the balance and lifetime total. |
| `manual_cps()` | Returns manual clicks recorded during the last second. |
| `auto_clickers()` / `total_cps()` | Gets the auto-clicker count / combined manual and automatic clicks per second. |
| `count_per_second()` | Estimates reacts earned per second. |
| `auto_click_tick()` | Applies one second of auto-clicker earnings. Call it on a one-second timer. |
| `buy_upgrade(kind)` | Buys a regular upgrade if there are enough reacts; returns whether it succeeded. |
| `rebirth_threshold()` / `can_rebirth()` | Gets the lifetime-react threshold / checks if rebirth is available. |
| `points_gain()` | Calculates the points awarded by the next rebirth. |
| `show_rebirth_popup()` | Checks whether the rebirth prompt should be shown. |
| `dismiss_rebirth_popup()` / `reopen_rebirth_popup()` | Dismisses or reopens that prompt. |
| `do_rebirth()` | Performs a rebirth when available, returning the points awarded or `None`. |
| `buy_rebirth_upgrade(kind)` | Buys a permanent rebirth upgrade if affordable; returns whether it succeeded. |
| `apply_offline_gain(away)` | Applies offline earnings for a `Duration` when the offline upgrade is owned. |
| `reset_save()` | Resets the in-memory game state to its initial values. |

Regular upgrades are `Power`, `Multi`, `AutoClicker`, and `Exponent`.
Rebirth upgrades are `Boost`, `Headstart`, `Investors`, `AiMarket`, and
`Offline`.

## Gambling game

The gambling types and functions are in `game_utils::gambling_games`.
Payout functions return the payout amount, including a normal winning bet where
applicable. They do not modify the caller's balance.

### Game odds and payouts

The terminal deducts the wager before calling a game. The payout is added back
after the result, so net profit is `payout - wager`.

| Game | Chance | Payout | Notes |
| --- | --- | --- | --- |
| Slots: three matching symbols | 7 / 343 (about 2.04%) | `10 * wager` | 7 possible symbols on each of 3 reels. |
| Slots: matching pair of 5, 6, or 7 | 54 / 343 (about 15.74%) | `2 * wager` | Exactly two symbols match in 5, 6, or 7 and the third differs. Three matching symbols use the triple payout instead. |
| Craps: initial 7 or 11 | 8 / 36 (22.22%) | `2 * wager` | Immediate win on the opening roll. |
| Craps: initial 2, 3, or 12 | 4 / 36 (11.11%) | `0` | Immediate loss on the opening roll. |
| Craps: establish a point | 24 / 36 (66.67%) | Resolved by reroll | A point is established when the opening roll is 4, 5, 6, 8, 9, or 10. |
| Roulette: red or black | 18 / 38 (47.37%) | `2 * wager` | Green pockets 0 and 37 do not match. |
| Roulette: green | 2 / 38 (5.26%) | `18 * wager` | Pockets 0 and 37 are green. |
| Roulette: exact number | 1 / 38 (2.63%) | `36 * wager` | Includes every number from 0 through 37. |
| Coin flip | 1 / 2 (50%) | `2 * wager` | Heads and tails have equal odds. |
| Number game | 1 / 10 (10%) | `3 * wager` | The answer is randomly selected from 1 through 10. |
| Blackjack | Varies | Dealer bust: `3 * wager`; win: `2 * wager`; push: `wager`; loss: `0` | Probability depends on the cards and player decisions. |
| Random game | Blackjack/Craps/Roulette/Coin Flip: 1 / 6 each; Number Game: 2 / 6 | Depends on selected game | Randomly selects an integer from 0 through 5; 4 and 5 both select Number Game. |

```rust
use my_utilities::game_utils::gambling_games::{
    bet, spin, slot_payout,
};

fn play() {
    let (points_left, wager) = bet(100);
    let middle_row = spin();
    println!(
        "Bet {wager}; points left: {points_left}; \
         result: {middle_row:?}; payout: {}",
        slot_payout(middle_row, wager)
    );
}
```

### Betting and slot-machine functions

| Function | What it does |
| --- | --- |
| `bet(points) -> (u64, u64)` | Prompts for a wager no greater than `points`. Returns `(remaining_points, wager)`. |
| `spin() -> [u64; 3]` | Prints a slot-style grid and returns the three symbols in the middle row. |
| `slot_spin() -> [u64; 3]` | Generates a three-symbol slot result without printing the grid. |
| `slot_payout(result, wager) -> u64` | Pays `10 * wager` for three matching symbols and `2 * wager` for a matching pair of symbols 5, 6, or 7. Otherwise pays `0`. |

### Dice and craps functions

| Function or type | What it does |
| --- | --- |
| `die_roll() -> u64` | Rolls a six-sided die and returns a value from 1 through 6. |
| `CrapsResult` | Stores `rolls`, the `point`, and whether the pass attempt `won`. |
| `play_craps() -> CrapsResult` | Plays one craps pass. The initial 7 or 11 wins, 2, 3, or 12 loses, and established points are resolved by rerolling. |
| `craps_payout(result, wager) -> u64` | Pays `2 * wager` when `result.won` is true; otherwise pays `0`. |

### Roulette functions

| Function or type | What it does |
| --- | --- |
| `RouletteBet` | A bet enum: `Red`, `Black`, `Green`, or `Number(u64)`. |
| `RouletteBet::label()` | Returns the display label for a roulette bet. |
| `RouletteBet::next()` / `previous()` | Moves to the next or previous roulette-bet choice, including number 00. |
| `RouletteResult` | Stores the `wheel` number, whether it is `red`, and whether it is `green`. |
| `RouletteResult::shown()` | Returns the wheel number as text, with 37 displayed as `00`. |
| `roulette_spin() -> RouletteResult` | Spins a 38-pocket wheel using values 0 through 37. |
| `roulette_won(result, bet) -> bool` | Checks whether a roulette result matches the selected bet. |
| `roulette_payout(result, bet, wager) -> u64` | Pays red or black `2 * wager`, green `18 * wager`, or a number `36 * wager`; losing bets pay `0`. |

### Coin-flip and number functions

| Function or type | What it does |
| --- | --- |
| `CoinSide` | A coin choice: `Heads` or `Tails`. |
| `CoinSide::label()` | Returns `"Heads"` or `"Tails"`. |
| `CoinSide::toggled()` | Returns the opposite coin side. |
| `coin_flip(side) -> (bool, bool)` | Flips a coin and returns `(heads, won)`. |
| `coin_flip_payout(won, wager) -> u64` | Pays `2 * wager` on a win and `0` on a loss. |
| `number_game(guess) -> (u64, bool)` | Randomly selects a number from 1 through 10 and reports whether `guess` matches it. |
| `number_game_payout(won, wager) -> u64` | Pays `3 * wager` on a win and `0` on a loss. |

### Blackjack functions

| Function or type | What it does |
| --- | --- |
| `BlackjackHand` | Stores the player's `player` cards, dealer's `dealer` cards, hand `bet`, and whether it is `finished`. |
| `draw_card_rank() -> u64` | Draws a random card rank from 1 (ace) through 13. |
| `blackjack_score(cards) -> u64` | Calculates a blackjack hand score, adjusting aces from 11 to 1 as needed to avoid a bust. |
| `start_blackjack(bet) -> BlackjackHand` | Deals two cards each to the player and dealer. |
| `blackjack_hit(hand)` | Adds a card to the player's hand and finishes the hand after reaching 21 or busting. |
| `blackjack_stand(hand) -> u64` | Lets the dealer draw to 17, finishes the hand, and returns the payout. |
| `blackjack_payout(hand) -> u64` | Pays `3 * bet` for a dealer bust, `2 * bet` for a player win, `bet` for a push, and `0` for a player bust or dealer win. |

### Random game helper

| Function | What it does |
| --- | --- |
| `random_game() -> u64` | Returns a random value from 0 through 5. |
