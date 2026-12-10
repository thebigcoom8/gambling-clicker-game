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

The gambling functions are in `game_utils::gambling_games`:

```rust
use my_utilities::game_utils::gambling_games::{bet, spin};

fn play() {
    let (points_left, wager) = bet(100);
    let middle_row = spin();
    println!("Bet {wager}; points left: {points_left}; result: {middle_row:?}");
}
```

- `bet(points) -> (u64, u64)` prompts for a bet no greater than `points` and
  returns `(remaining_points, bet)`.
- `spin() -> [u64; 3]` displays a slot-style grid and returns the three values
  in its middle row.
