use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use my_utilities::game_utils::clicker_game::{
    format_rebirth_upgrade_level, format_upgrade_level, ClickerGame, RebirthUpgradeKind,
    UpgradeKind,
};
use my_utilities::game_utils::gambling_games::{
    blackjack_hit, blackjack_payout, blackjack_score, blackjack_stand, coin_flip, coin_flip_payout,
    craps_payout, number_game, number_game_payout, play_craps, random_game, roulette_payout,
    roulette_spin, roulette_won, slot_payout, slot_spin, start_blackjack, BlackjackHand, CoinSide,
    RouletteBet,
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState, Paragraph, Tabs},
    Frame, Terminal,
};
use std::time::{Duration, Instant};
use std::{
    env, fs,
    io::{self, stdout},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Game,
    Rebirth,
    Casino,
}

impl Tab {
    fn next(self) -> Self {
        match self {
            Tab::Game => Tab::Rebirth,
            Tab::Rebirth => Tab::Casino,
            Tab::Casino => Tab::Game,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Click,
    Power,
    Multi,
    AutoClicker,
    Exponent,
    Slots,
    Blackjack,
    Craps,
    Roulette,
    CoinFlip,
    NumberGame,
    RandomGame,
    Rebirth,
    Boost,
    Headstart,
    Investors,
    AiMarket,
    Offline,
    Reset,
    Quit,
}

impl Action {
    fn label(self) -> &'static str {
        match self {
            Action::Click => "Click",
            Action::Power => "Power",
            Action::Multi => "Multi",
            Action::AutoClicker => "Auto Clicker",
            Action::Exponent => "Exponent",
            Action::Slots => "Slots",
            Action::Blackjack => "Blackjack",
            Action::Craps => "Craps",
            Action::Roulette => "Roulette",
            Action::CoinFlip => "Coin Flip",
            Action::NumberGame => "Number Game",
            Action::RandomGame => "Random Game",
            Action::Rebirth => "Rebirth",
            Action::Boost => "Boost",
            Action::Headstart => "Vibe Coding",
            Action::Investors => "Investors",
            Action::AiMarket => "AI Market",
            Action::Offline => "Intern",
            Action::Reset => "Reset save",
            Action::Quit => "Quit",
        }
    }

    fn description(self, game: &ClickerGame) -> String {
        match self {
            Action::Click => format!("Gain {} react(s) per click.", game.click_value()),
            Action::Power => format!(
                "Level {}, cost {}.",
                game.upgrade(UpgradeKind::Power).level,
                game.upgrade(UpgradeKind::Power).cost
            ),
            Action::Multi => format!(
                "Level {}, cost {}.",
                game.upgrade(UpgradeKind::Multi).level,
                game.upgrade(UpgradeKind::Multi).cost
            ),
            Action::AutoClicker => format!(
                "Level {}, cost {}.",
                game.upgrade(UpgradeKind::AutoClicker).level,
                game.upgrade(UpgradeKind::AutoClicker).cost
            ),
            Action::Exponent => format!(
                "Level {}, cost {}.",
                game.upgrade(UpgradeKind::Exponent).level,
                game.upgrade(UpgradeKind::Exponent).cost
            ),
            Action::Slots => {
                "Wager reacts and match symbols. Press left/right to change wager.".to_string()
            }
            Action::Blackjack => "Wager reacts, deal a hand, then hit or stand.".to_string(),
            Action::Craps => "Roll dice: 7 or 11 wins; 2, 3, or 12 loses.".to_string(),
            Action::Roulette => "Choose a red, black, green, or number bet.".to_string(),
            Action::CoinFlip => "Choose heads or tails for a 1:1 payout.".to_string(),
            Action::NumberGame => "Guess 1-10. A correct guess pays 3x your bet.".to_string(),
            Action::RandomGame => "Play one randomly selected casino game.".to_string(),
            Action::Rebirth => format!(
                "Reset run upgrades for {} rebirth point(s). Lifetime earned: {}.",
                game.points_gain(),
                game.earned
            ),
            Action::Boost => format!(
                "Level {}, cost {} points.",
                game.rebirth_upgrade(RebirthUpgradeKind::Boost).level,
                game.rebirth_upgrade(RebirthUpgradeKind::Boost).cost
            ),
            Action::Headstart => format!(
                "Level {}, cost {} points.",
                game.rebirth_upgrade(RebirthUpgradeKind::Headstart).level,
                game.rebirth_upgrade(RebirthUpgradeKind::Headstart).cost
            ),
            Action::Investors => format!(
                "Level {}, cost {} points.",
                game.rebirth_upgrade(RebirthUpgradeKind::Investors).level,
                game.rebirth_upgrade(RebirthUpgradeKind::Investors).cost
            ),
            Action::AiMarket => format!(
                "Level {}, cost {} points.",
                game.rebirth_upgrade(RebirthUpgradeKind::AiMarket).level,
                game.rebirth_upgrade(RebirthUpgradeKind::AiMarket).cost
            ),
            Action::Offline => format!(
                "Level {}, cost {} points.",
                game.rebirth_upgrade(RebirthUpgradeKind::Offline).level,
                game.rebirth_upgrade(RebirthUpgradeKind::Offline).cost
            ),
            Action::Reset => "Clear all progress and return to a new game.".to_string(),
            Action::Quit => "Close the terminal interface.".to_string(),
        }
    }
}

struct App {
    game: ClickerGame,
    tab: Tab,
    selected: usize,
    slot_wager: u64,
    casino_wager: u64,
    wager_input: Option<String>,
    roulette_bet: RouletteBet,
    coin_side: CoinSide,
    number_guess: u64,
    blackjack: Option<BlackjackHand>,
    feedback: String,
    should_quit: bool,
    last_tick: Instant,
    save_path: PathBuf,
    dirty: bool,
}

impl App {
    fn new() -> io::Result<Self> {
        let save_path = save_path()?;
        let saved_game = load_game(&save_path)?;
        let (game, feedback) = match saved_game {
            Some(game) => (game, "Save loaded.".to_string()),
            None => (ClickerGame::new(), "Welcome to the casino.".to_string()),
        };
        Ok(Self::from_game(game, feedback, save_path))
    }

    fn from_game(game: ClickerGame, feedback: String, save_path: PathBuf) -> Self {
        Self {
            game,
            tab: Tab::Game,
            selected: 0,
            slot_wager: 10,
            casino_wager: 10,
            wager_input: None,
            roulette_bet: RouletteBet::Red,
            coin_side: CoinSide::Heads,
            number_guess: 5,
            blackjack: None,
            feedback,
            should_quit: false,
            last_tick: Instant::now(),
            save_path,
            dirty: false,
        }
    }

    fn actions(&self) -> &'static [Action] {
        match self.tab {
            Tab::Game => &[
                Action::Click,
                Action::Power,
                Action::Multi,
                Action::AutoClicker,
                Action::Exponent,
                Action::Slots,
                Action::Rebirth,
                Action::Reset,
                Action::Quit,
            ],
            Tab::Rebirth => &[
                Action::Boost,
                Action::Headstart,
                Action::Investors,
                Action::AiMarket,
                Action::Offline,
                Action::Reset,
                Action::Quit,
            ],
            Tab::Casino => &[
                Action::Slots,
                Action::Blackjack,
                Action::Craps,
                Action::Roulette,
                Action::CoinFlip,
                Action::NumberGame,
                Action::RandomGame,
                Action::Quit,
            ],
        }
    }

    fn selected_action(&self) -> Action {
        self.actions()[self.selected.min(self.actions().len().saturating_sub(1))]
    }

    fn selected_action_accepts_wager(&self) -> bool {
        self.tab == Tab::Casino
            && matches!(
                self.selected_action(),
                Action::Slots
                    | Action::Blackjack
                    | Action::Craps
                    | Action::Roulette
                    | Action::CoinFlip
                    | Action::NumberGame
                    | Action::RandomGame
            )
    }

    fn type_wager_digit(&mut self, digit: char) {
        if !self.selected_action_accepts_wager() {
            return;
        }
        let input = self.wager_input.get_or_insert_with(String::new);
        input.push(digit);
        self.feedback = format!("Wager entry: {input}");
    }

    fn erase_wager_digit(&mut self) {
        if let Some(input) = self.wager_input.as_mut() {
            input.pop();
            if input.is_empty() {
                self.wager_input = None;
                self.feedback = "Wager entry canceled.".to_string();
            } else {
                self.feedback = format!("Wager entry: {input}");
            }
        }
    }

    fn commit_wager_input(&mut self) {
        let Some(input) = self.wager_input.as_deref() else {
            self.activate();
            return;
        };
        match input.parse::<u64>() {
            Ok(wager) if wager > 0 && wager <= self.game.count => {
                self.casino_wager = wager;
                self.wager_input = None;
                self.feedback = format!("Wager set to {wager} reacts.");
            }
            Ok(_) => {
                self.feedback = format!(
                    "Wager must be between 1 and your balance ({}).",
                    self.game.count
                );
            }
            Err(_) => {
                self.feedback = "Wager is too large to represent.".to_string();
            }
        }
    }

    fn switch_tab(&mut self) {
        self.wager_input = None;
        self.tab = self.tab.next();
        self.selected = 0;
    }

    fn move_selection(&mut self, delta: i32) {
        self.wager_input = None;
        let len = self.actions().len();
        if len == 0 {
            return;
        }
        let next = if delta >= 0 {
            (self.selected + delta as usize) % len
        } else {
            (self.selected + len - ((-delta) as usize % len)) % len
        };
        self.selected = next;
    }

    fn tick(&mut self) {
        if self.last_tick.elapsed() >= Duration::from_secs(1) {
            self.game.auto_click_tick();
            self.dirty |= self.game.auto_clickers() > 0;
            self.last_tick = Instant::now();
        }
    }

    fn save_if_dirty(&mut self) -> io::Result<()> {
        if self.dirty {
            save_game(&self.save_path, &self.game)?;
            self.dirty = false;
        }
        Ok(())
    }

    fn adjust_wager(&mut self, delta: i64) {
        if self.game.count == 0 {
            self.slot_wager = 1;
            self.casino_wager = 1;
            return;
        }
        let current = self.slot_wager as i128;
        let adjusted = (current + delta as i128).clamp(1, self.game.count as i128);
        self.slot_wager = adjusted as u64;
        let casino = (self.casino_wager as i128 + delta as i128).clamp(1, self.game.count as i128);
        self.casino_wager = casino as u64;
    }

    fn adjust_casino_choice(&mut self, previous: bool) {
        match self.selected_action() {
            Action::Roulette => {
                self.roulette_bet = if previous {
                    self.roulette_bet.previous()
                } else {
                    self.roulette_bet.next()
                };
            }
            Action::CoinFlip => self.coin_side = self.coin_side.toggled(),
            Action::NumberGame => {
                let next = if previous {
                    self.number_guess.saturating_sub(1)
                } else {
                    self.number_guess.saturating_add(1)
                };
                self.number_guess = next.clamp(1, 10);
            }
            _ => {}
        }
    }

    fn activate(&mut self) {
        match self.selected_action() {
            Action::Click => {
                let gain = self.game.handle_click();
                self.feedback = format!("Gained {gain} react(s).");
            }
            Action::Power => self.buy_upgrade(UpgradeKind::Power),
            Action::Multi => self.buy_upgrade(UpgradeKind::Multi),
            Action::AutoClicker => self.buy_upgrade(UpgradeKind::AutoClicker),
            Action::Exponent => self.buy_upgrade(UpgradeKind::Exponent),
            Action::Slots => self.play_slots(),
            Action::Blackjack => self.play_blackjack(),
            Action::Craps => self.play_craps(),
            Action::Roulette => self.play_roulette(),
            Action::CoinFlip => self.play_coin_flip(),
            Action::NumberGame => self.play_number_game(),
            Action::RandomGame => self.play_random_game(),
            Action::Rebirth => match self.game.do_rebirth() {
                Some(points) => {
                    self.feedback = format!("Rebirth complete! Gained {points} rebirth point(s).")
                }
                None => {
                    self.feedback = format!(
                        "You need {} lifetime reacts to rebirth.",
                        self.game.rebirth_threshold()
                    )
                }
            },
            Action::Boost => self.buy_rebirth_upgrade(RebirthUpgradeKind::Boost),
            Action::Headstart => self.buy_rebirth_upgrade(RebirthUpgradeKind::Headstart),
            Action::Investors => self.buy_rebirth_upgrade(RebirthUpgradeKind::Investors),
            Action::AiMarket => self.buy_rebirth_upgrade(RebirthUpgradeKind::AiMarket),
            Action::Offline => self.buy_rebirth_upgrade(RebirthUpgradeKind::Offline),
            Action::Reset => {
                self.game.reset_save();
                self.slot_wager = 10;
                self.casino_wager = 10;
                self.feedback = "Save reset.".to_string();
            }
            Action::Quit => self.should_quit = true,
        }
        self.slot_wager = self.slot_wager.min(self.game.count.max(1));
        self.casino_wager = self.casino_wager.min(self.game.count.max(1));
        self.dirty = true;
    }

    fn buy_upgrade(&mut self, kind: UpgradeKind) {
        if self.game.buy_upgrade(kind) {
            self.feedback = "Upgrade purchased.".to_string();
        } else {
            self.feedback = "Not enough reacts for that upgrade.".to_string();
        }
    }

    fn buy_rebirth_upgrade(&mut self, kind: RebirthUpgradeKind) {
        if self.game.buy_rebirth_upgrade(kind) {
            self.feedback = "Permanent upgrade purchased.".to_string();
        } else {
            self.feedback = "Not enough rebirth points or upgrade is maxed.".to_string();
        }
    }

    fn play_slots(&mut self) {
        if self.game.count == 0 {
            self.feedback = "You need reacts to spin.".to_string();
            return;
        }
        let wager = if self.tab == Tab::Casino {
            self.casino_wager.min(self.game.count)
        } else {
            self.slot_wager.min(self.game.count)
        };
        self.game.count -= wager;
        let result = slot_spin();
        let payout = slot_payout(result, wager);
        self.game.count = self.game.count.saturating_add(payout);
        self.game.earned = self.game.earned.saturating_add(payout);
        self.feedback = if payout == 0 {
            format!("Slots: {result:?} - no match.")
        } else {
            format!("Slots: {result:?} - won {payout} react(s).")
        };
    }

    fn play_craps(&mut self) {
        let wager = self.casino_wager.min(self.game.count);
        if wager == 0 {
            self.feedback = "You need reacts to place a bet.".to_string();
        } else {
            self.game.count -= wager;
            let result = play_craps();
            let payout = craps_payout(&result, wager);
            self.game.count = self.game.count.saturating_add(payout);
            self.game.earned = self.game.earned.saturating_add(payout);
            self.feedback = format!(
                "Craps: point {}, rolls {:?} - {}",
                result.point,
                result.rolls,
                if result.won {
                    format!("won {payout}!")
                } else {
                    "lost.".to_string()
                }
            );
        }
    }

    fn play_roulette(&mut self) {
        let wager = self.casino_wager.min(self.game.count);
        if wager == 0 {
            self.feedback = "You need reacts to place a bet.".to_string();
        } else {
            self.game.count -= wager;
            let result = roulette_spin();
            let won = roulette_won(result, self.roulette_bet);
            let payout = roulette_payout(result, self.roulette_bet, wager);
            self.game.count = self.game.count.saturating_add(payout);
            self.game.earned = self.game.earned.saturating_add(payout);
            self.feedback = format!(
                "Roulette: {} - {}",
                result.shown(),
                if won {
                    format!("won {payout}!")
                } else {
                    "lost.".to_string()
                }
            );
        }
    }

    fn play_coin_flip(&mut self) {
        let wager = self.casino_wager.min(self.game.count);
        if wager == 0 {
            self.feedback = "You need reacts to place a bet.".to_string();
        } else {
            self.game.count -= wager;
            let (heads, won) = coin_flip(self.coin_side);
            let payout = coin_flip_payout(won, wager);
            self.game.count = self.game.count.saturating_add(payout);
            self.game.earned = self.game.earned.saturating_add(payout);
            self.feedback = format!(
                "Coin: {} - {}",
                if heads { "heads" } else { "tails" },
                if won {
                    format!("won {payout}!")
                } else {
                    "lost.".to_string()
                }
            );
        }
    }

    fn play_number_game(&mut self) {
        let wager = self.casino_wager.min(self.game.count);
        if wager == 0 {
            self.feedback = "You need reacts to place a bet.".to_string();
        } else {
            self.game.count -= wager;
            let (answer, won) = number_game(self.number_guess);
            let payout = number_game_payout(won, wager);
            self.game.count = self.game.count.saturating_add(payout);
            self.game.earned = self.game.earned.saturating_add(payout);
            self.feedback = format!(
                "Number: answer {answer}, guess {} - {}",
                self.number_guess,
                if won {
                    format!("won {payout}!")
                } else {
                    "lost.".to_string()
                }
            );
        }
    }

    fn play_random_game(&mut self) {
        match random_game() {
            0 => self.play_slots(),
            1 => self.play_blackjack(),
            2 => self.play_craps(),
            3 => self.play_roulette(),
            4 => self.play_coin_flip(),
            _ => self.play_number_game(),
        }
    }

    fn play_blackjack(&mut self) {
        if let Some(state) = self.blackjack.as_ref() {
            if !state.finished {
                self.blackjack_stand();
                return;
            }
        }
        if self.game.count == 0 {
            self.feedback = "You need reacts to place a blackjack bet.".to_string();
            return;
        }
        let bet = self.casino_wager.min(self.game.count);
        self.game.count -= bet;
        let mut state = start_blackjack(bet);
        let player_score = blackjack_score(&state.player);
        let dealer_score = blackjack_score(&state.dealer);
        if player_score == 21 {
            state.finished = true;
            let payout = blackjack_payout(&state);
            self.game.count = self.game.count.saturating_add(payout);
            self.game.earned = self.game.earned.saturating_add(payout);
            self.feedback = if dealer_score == 21 {
                "Both hit blackjack - push.".to_string()
            } else {
                format!("Blackjack! Won {payout}!")
            };
        } else {
            self.feedback = "Your turn: hit or stand.".to_string();
        }
        self.blackjack = Some(state);
    }

    fn blackjack_hit(&mut self) {
        let Some(state) = self.blackjack.as_mut() else {
            self.feedback = "Press Enter to deal a blackjack hand first.".to_string();
            return;
        };
        if state.finished {
            return;
        }
        blackjack_hit(state);
        self.dirty = true;
        let score = blackjack_score(&state.player);
        if score > 21 {
            self.feedback = format!("Bust with {score}. Dealer wins.");
        } else if score == 21 {
            let payout = blackjack_stand(state);
            self.game.count = self.game.count.saturating_add(payout);
            self.game.earned = self.game.earned.saturating_add(payout);
            self.feedback = format!("21 - won {payout}!");
        } else {
            self.feedback = format!("Your score: {score}. Hit or stand?");
        }
    }

    fn blackjack_stand(&mut self) {
        let Some(state) = self.blackjack.as_mut() else {
            self.feedback = "Press Enter to deal a blackjack hand first.".to_string();
            return;
        };
        if state.finished {
            return;
        }
        let payout = blackjack_stand(state);
        self.dirty = true;
        let player_score = blackjack_score(&state.player);
        let dealer_score = blackjack_score(&state.dealer);
        let feedback = if payout == 0 {
            format!("Dealer {dealer_score}, player {player_score} - lose.")
        } else if payout == state.bet {
            format!("Dealer {dealer_score}, player {player_score} - push.")
        } else {
            format!("Dealer {dealer_score}, player {player_score} - won {payout}!")
        };
        self.game.count = self.game.count.saturating_add(payout);
        self.game.earned = self.game.earned.saturating_add(payout);
        self.feedback = feedback;
    }
}

fn save_path() -> io::Result<PathBuf> {
    let base = if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        PathBuf::from(data_home)
    } else if let Some(app_data) = env::var_os("APPDATA") {
        PathBuf::from(app_data)
    } else if let Some(home) = env::var_os("HOME") {
        PathBuf::from(home).join(".local").join("share")
    } else {
        env::current_dir()?
    };
    Ok(base.join("my-utilities").join("save.json"))
}

fn load_game(path: &Path) -> io::Result<Option<ClickerGame>> {
    let contents = match fs::read(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let game = serde_json::from_slice(&contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(Some(game))
}

fn save_game(path: &Path, game: &ClickerGame) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let contents = serde_json::to_vec_pretty(game)
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?;
    fs::write(path, contents)
}

pub fn menu() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let result = run(&mut terminal);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut app = App::new()?;
    while !app.should_quit {
        terminal.draw(|frame| draw(frame, &mut app))?;
        app.tick();
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char(digit) if digit.is_ascii_digit() => app.type_wager_digit(digit),
                    KeyCode::Backspace => app.erase_wager_digit(),
                    KeyCode::Esc if app.wager_input.is_some() => {
                        app.wager_input = None;
                        app.feedback = "Wager entry canceled.".to_string();
                    }
                    KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
                    KeyCode::Char('\t') => app.switch_tab(),
                    KeyCode::Tab => app.switch_tab(),
                    KeyCode::Up | KeyCode::Char('k') => app.move_selection(-1),
                    KeyCode::Down | KeyCode::Char('j') => app.move_selection(1),
                    KeyCode::Left => {
                        if app.tab == Tab::Casino {
                            app.adjust_casino_choice(true);
                        } else {
                            app.adjust_wager(-10);
                        }
                    }
                    KeyCode::Right => {
                        if app.tab == Tab::Casino {
                            app.adjust_casino_choice(false);
                        } else {
                            app.adjust_wager(10);
                        }
                    }
                    KeyCode::Char('h')
                        if app.tab == Tab::Casino && app.selected_action() == Action::Blackjack =>
                    {
                        app.blackjack_hit()
                    }
                    KeyCode::Char('s')
                        if app.tab == Tab::Casino && app.selected_action() == Action::Blackjack =>
                    {
                        app.blackjack_stand()
                    }
                    KeyCode::Char('h') => app.move_selection(-1),
                    KeyCode::Char('l') => app.move_selection(1),
                    KeyCode::Char('[') => app.adjust_wager(-10),
                    KeyCode::Char(']') => app.adjust_wager(10),
                    KeyCode::Enter if app.wager_input.is_some() => app.commit_wager_input(),
                    KeyCode::Enter | KeyCode::Char(' ') => app.activate(),
                    KeyCode::Char('r') if app.tab == Tab::Rebirth => app.activate(),
                    _ => {}
                }
            }
        }
        app.save_if_dirty()?;
    }
    app.save_if_dirty()?;
    Ok(())
}

fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.size();
    let rows = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(5),
        Constraint::Min(10),
        Constraint::Length(3),
    ])
    .split(area);

    let title = Block::bordered()
        .title(" CLICKER CASINO ")
        .title_style(Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD));
    frame.render_widget(title, rows[0]);

    let stats = Layout::horizontal([
        Constraint::Ratio(1, 4),
        Constraint::Ratio(1, 4),
        Constraint::Ratio(1, 4),
        Constraint::Ratio(1, 4),
    ])
    .split(rows[1]);
    for (area, label, value) in [
        (stats[0], "REACTS", app.game.count.to_string()),
        (stats[1], "LIFETIME", app.game.earned.to_string()),
        (stats[2], "PER CLICK", app.game.click_value().to_string()),
        (stats[3], "REBIRTHS", app.game.rebirths.to_string()),
    ] {
        let block = Block::bordered().title(label);
        let paragraph = Paragraph::new(Line::from(value))
            .block(block)
            .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(paragraph, area);
    }

    let body =
        Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)]).split(rows[2]);
    let tabs = Layout::vertical([Constraint::Length(3), Constraint::Min(7)]).split(body[0]);
    let tab_titles = vec![
        Line::from(" Game "),
        Line::from(" Rebirth "),
        Line::from(" Cosino "),
    ];
    let tab_index = match app.tab {
        Tab::Game => 0,
        Tab::Rebirth => 1,
        Tab::Casino => 2,
    };
    frame.render_widget(
        Tabs::new(tab_titles)
            .select(tab_index)
            .highlight_style(Style::new().fg(Color::Black).bg(Color::Yellow))
            .block(Block::bordered()),
        tabs[0],
    );

    let items: Vec<ListItem> = app
        .actions()
        .iter()
        .map(|action| ListItem::new(Line::from(format!("  {}", action.label()))))
        .collect();
    let mut list_state = ListState::default().with_selected(Some(app.selected));
    let list = List::new(items)
        .block(Block::bordered().title(" Actions "))
        .highlight_style(Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        .highlight_symbol(">");
    frame.render_stateful_widget(list, tabs[1], &mut list_state);

    let detail = Block::bordered().title(" Details ");
    let action = app.selected_action();
    let mut lines = vec![
        Line::from(Span::styled(
            action.label(),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(action.description(&app.game)),
    ];
    let wager_display = app.wager_input.clone().unwrap_or_else(|| {
        if app.tab == Tab::Casino {
            app.casino_wager.min(app.game.count.max(1)).to_string()
        } else {
            app.slot_wager.min(app.game.count.max(1)).to_string()
        }
    });
    match action {
        Action::Power => lines.push(upgrade_detail(
            "Current",
            format_upgrade_level(
                UpgradeKind::Power,
                app.game.upgrade(UpgradeKind::Power).level,
            ),
        )),
        Action::Multi => lines.push(upgrade_detail(
            "Current",
            format_upgrade_level(
                UpgradeKind::Multi,
                app.game.upgrade(UpgradeKind::Multi).level,
            ),
        )),
        Action::AutoClicker => lines.push(upgrade_detail(
            "CPS",
            format!("{}", app.game.auto_clickers()),
        )),
        Action::Exponent => lines.push(upgrade_detail(
            "Multiplier",
            format_upgrade_level(
                UpgradeKind::Exponent,
                app.game.upgrade(UpgradeKind::Exponent).level,
            ),
        )),
        Action::Slots => lines.push(upgrade_detail(
            if app.wager_input.is_some() {
                "Enter wager"
            } else {
                "Wager"
            },
            wager_display.clone(),
        )),
        Action::Boost => lines.push(upgrade_detail(
            "Effect",
            format_rebirth_upgrade_level(
                RebirthUpgradeKind::Boost,
                app.game.rebirth_upgrade(RebirthUpgradeKind::Boost).level,
            ),
        )),
        Action::Headstart => lines.push(upgrade_detail(
            "Effect",
            format_rebirth_upgrade_level(
                RebirthUpgradeKind::Headstart,
                app.game
                    .rebirth_upgrade(RebirthUpgradeKind::Headstart)
                    .level,
            ),
        )),
        Action::Investors => lines.push(upgrade_detail(
            "Effect",
            format_rebirth_upgrade_level(
                RebirthUpgradeKind::Investors,
                app.game
                    .rebirth_upgrade(RebirthUpgradeKind::Investors)
                    .level,
            ),
        )),
        Action::AiMarket => lines.push(upgrade_detail(
            "Effect",
            format_rebirth_upgrade_level(
                RebirthUpgradeKind::AiMarket,
                app.game.rebirth_upgrade(RebirthUpgradeKind::AiMarket).level,
            ),
        )),
        Action::Offline => lines.push(upgrade_detail(
            "Effect",
            format_rebirth_upgrade_level(
                RebirthUpgradeKind::Offline,
                app.game.rebirth_upgrade(RebirthUpgradeKind::Offline).level,
            ),
        )),
        Action::Blackjack
        | Action::Craps
        | Action::Roulette
        | Action::CoinFlip
        | Action::NumberGame
        | Action::RandomGame => {
            lines.push(upgrade_detail(
                if app.wager_input.is_some() {
                    "Enter wager"
                } else {
                    "Wager"
                },
                wager_display,
            ));
            match action {
                Action::Roulette => {
                    lines.push(upgrade_detail("Bet", app.roulette_bet.label()));
                }
                Action::CoinFlip => {
                    lines.push(upgrade_detail("Side", app.coin_side.label().to_string()));
                }
                Action::NumberGame => {
                    lines.push(upgrade_detail("Guess", app.number_guess.to_string()));
                }
                Action::Blackjack => {
                    if let Some(state) = &app.blackjack {
                        lines.push(upgrade_detail(
                            "Player",
                            format!(
                                "{} ({})",
                                format_cards(&state.player),
                                blackjack_score(&state.player)
                            ),
                        ));
                        lines.push(upgrade_detail(
                            "Dealer",
                            format!(
                                "{} ({})",
                                format_cards(&state.dealer),
                                blackjack_score(&state.dealer)
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        &app.feedback,
        Style::new().fg(Color::Green),
    )));
    frame.render_widget(Paragraph::new(lines).block(detail), body[1]);

    let footer = match app.tab {
        Tab::Game => " ↑/↓ Navigate  Enter Select  ←/→ Adjust wager  Tab Switch  q Quit ",
        Tab::Rebirth => " ↑/↓ Navigate  Enter Buy  Tab Switch  q Quit ",
        Tab::Casino => {
            " Type wager  Enter Set/Play  Backspace Edit  ←/→ Choice  H/S Blackjack  Tab Switch  q Quit "
        }
    };
    frame.render_widget(Paragraph::new(footer).block(Block::bordered()), rows[3]);
}

fn upgrade_detail(label: &str, value: String) -> Line<'static> {
    Line::from(vec![
        Span::raw(format!("{label}: ")),
        Span::styled(value, Style::new().fg(Color::Cyan)),
    ])
}

fn format_cards(cards: &[u64]) -> String {
    cards
        .iter()
        .map(|rank| match rank {
            1 => "A".to_string(),
            11 => "J".to_string(),
            12 => "Q".to_string(),
            13 => "K".to_string(),
            value => value.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{blackjack_score, load_game, save_game, slot_payout, App, Tab};
    use my_utilities::game_utils::clicker_game::{ClickerGame, UpgradeKind};
    use std::{fs, path::PathBuf};

    fn app_for_test() -> App {
        App::from_game(ClickerGame::new(), "test".to_string(), PathBuf::new())
    }

    #[test]
    fn slot_payout_rewards_triples_pairs_and_no_matches() {
        assert_eq!(slot_payout([3, 3, 3], 10), 100);
        assert_eq!(slot_payout([5, 5, 3], 10), 20);
        assert_eq!(slot_payout([3, 3, 5], 10), 0);
        assert_eq!(slot_payout([1, 3, 5], 10), 0);
    }

    #[test]
    fn blackjack_score_converts_aces_when_needed() {
        assert_eq!(blackjack_score(&[1, 13, 9]), 20);
        assert_eq!(blackjack_score(&[1, 1, 9]), 21);
        assert_eq!(blackjack_score(&[13, 13, 10]), 30);
    }

    #[test]
    fn typed_wager_is_committed_without_spending_balance() {
        let mut app = app_for_test();
        app.tab = Tab::Casino;
        app.game.count = 100;
        app.type_wager_digit('4');
        app.type_wager_digit('2');
        app.commit_wager_input();

        assert_eq!(app.casino_wager, 42);
        assert_eq!(app.game.count, 100);
        assert!(app.wager_input.is_none());
    }

    #[test]
    fn typed_wager_above_balance_is_rejected() {
        let mut app = app_for_test();
        app.tab = Tab::Casino;
        app.game.count = 100;
        app.type_wager_digit('1');
        app.type_wager_digit('0');
        app.type_wager_digit('1');
        app.commit_wager_input();

        assert_eq!(app.casino_wager, 10);
        assert_eq!(app.game.count, 100);
        assert!(app.wager_input.is_some());
    }

    #[test]
    fn game_progress_round_trips_through_the_save_file() {
        let path = std::env::temp_dir().join(format!(
            "my-utilities-save-test-{}.json",
            std::process::id()
        ));
        let mut game = ClickerGame::new();
        game.count = 123;
        game.earned = 456;
        game.upgrades[0].level = 3;

        save_game(&path, &game).unwrap();
        let mut loaded = load_game(&path).unwrap().unwrap();
        fs::remove_file(path).unwrap();

        assert_eq!(loaded.count, 123);
        assert_eq!(loaded.earned, 456);
        assert_eq!(loaded.upgrade(UpgradeKind::Power).level, 3);
        assert_eq!(loaded.manual_cps(), 0);
    }
}
