use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const REBIRTH_BASE: f64 = 1.5;
pub const BOOST_BASE: f64 = 1.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeKind {
    Power,
    Multi,
    AutoClicker,
    Exponent,
}

impl UpgradeKind {
    const ALL: [Self; 4] = [Self::Power, Self::Multi, Self::AutoClicker, Self::Exponent];

    fn index(self) -> usize {
        match self {
            Self::Power => 0,
            Self::Multi => 1,
            Self::AutoClicker => 2,
            Self::Exponent => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RebirthUpgradeKind {
    Boost,
    Headstart,
    Investors,
    AiMarket,
    Offline,
}

impl RebirthUpgradeKind {
    const ALL: [Self; 5] = [
        Self::Boost,
        Self::Headstart,
        Self::Investors,
        Self::AiMarket,
        Self::Offline,
    ];

    fn index(self) -> usize {
        match self {
            Self::Boost => 0,
            Self::Headstart => 1,
            Self::Investors => 2,
            Self::AiMarket => 3,
            Self::Offline => 4,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UpgradeDefinition {
    pub stat_label: &'static str,
    pub button_label: &'static str,
    pub base_cost: u64,
    pub growth: u64,
    pub start_level: u64,
    pub max_level: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct UpgradeState {
    pub level: u64,
    pub cost: u64,
}

impl UpgradeState {
    fn from_definition(definition: UpgradeDefinition) -> Self {
        Self {
            level: definition.start_level,
            cost: definition.base_cost,
        }
    }
}

pub fn upgrade_definition(kind: UpgradeKind) -> UpgradeDefinition {
    match kind {
        UpgradeKind::Power => UpgradeDefinition {
            stat_label: "write a line of code",
            button_label: "+1 react per click",
            base_cost: 10,
            growth: 2,
            start_level: 1,
            max_level: None,
        },
        UpgradeKind::Multi => UpgradeDefinition {
            stat_label: "write a function",
            button_label: "+1x react on click",
            base_cost: 100,
            growth: 3,
            start_level: 1,
            max_level: None,
        },
        UpgradeKind::AutoClicker => UpgradeDefinition {
            stat_label: "Auto clickers",
            button_label: "deploy your app",
            base_cost: 500,
            growth: 4,
            start_level: 0,
            max_level: None,
        },
        UpgradeKind::Exponent => UpgradeDefinition {
            stat_label: "make an ad campaign",
            button_label: "+0.1 Exponential",
            base_cost: 4_000,
            growth: 5,
            start_level: 1,
            max_level: None,
        },
    }
}

pub fn rebirth_upgrade_definition(kind: RebirthUpgradeKind) -> UpgradeDefinition {
    match kind {
        RebirthUpgradeKind::Boost => UpgradeDefinition {
            stat_label: "Rebirth boost",
            button_label: "x1.25 all reacts",
            base_cost: 2,
            growth: 2,
            start_level: 0,
            max_level: None,
        },
        RebirthUpgradeKind::Headstart => UpgradeDefinition {
            stat_label: "vibe coding",
            button_label: "+1 free auto clicker after rebirth",
            base_cost: 3,
            growth: 3,
            start_level: 0,
            max_level: None,
        },
        RebirthUpgradeKind::Investors => UpgradeDefinition {
            stat_label: "Investors",
            button_label: "+100 reacts after rebirth",
            base_cost: 1,
            growth: 2,
            start_level: 0,
            max_level: None,
        },
        RebirthUpgradeKind::AiMarket => UpgradeDefinition {
            stat_label: "AI market",
            button_label: "+2 rebirth points per rebirth",
            base_cost: 4,
            growth: 3,
            start_level: 0,
            max_level: None,
        },
        RebirthUpgradeKind::Offline => UpgradeDefinition {
            stat_label: "buy an (unpaid) intern",
            button_label: "Earn reacts while offline",
            base_cost: 10,
            growth: 0,
            start_level: 0,
            max_level: Some(1),
        },
    }
}

pub fn points_for(earned: u64) -> u64 {
    ((earned as f64 / 10_000.0).sqrt().floor()) as u64
}

#[derive(Debug)]
pub struct ClickerGame {
    pub count: u64,
    pub earned: u64,
    pub rebirths: u64,
    pub rebirth_points: u64,
    pub upgrades: [UpgradeState; 4],
    pub rebirth_upgrades: [UpgradeState; 5],
    pub dismissed_rebirth_popup: bool,
    pub offline_gain: u64,
    click_times: VecDeque<Instant>,
}

impl Default for ClickerGame {
    fn default() -> Self {
        Self::new()
    }
}

impl ClickerGame {
    pub fn new() -> Self {
        Self {
            count: 0,
            earned: 0,
            rebirths: 0,
            rebirth_points: 0,
            upgrades: UpgradeKind::ALL.map(|kind| {
                UpgradeState::from_definition(upgrade_definition(kind))
            }),
            rebirth_upgrades: RebirthUpgradeKind::ALL
                .map(|kind| UpgradeState::from_definition(rebirth_upgrade_definition(kind))),
            dismissed_rebirth_popup: false,
            offline_gain: 0,
            click_times: VecDeque::new(),
        }
    }

    pub fn click_value(&self) -> u64 {
        let power = self.upgrade(UpgradeKind::Power).level as f64;
        let multi = self.upgrade(UpgradeKind::Multi).level as f64;
        let exponent_level = self.upgrade(UpgradeKind::Exponent).level;
        let exponent = 1.0 + exponent_level.saturating_sub(1) as f64 / 10.0;
        let boost_level = self
            .rebirth_upgrade(RebirthUpgradeKind::Boost)
            .level
            .min(i32::MAX as u64) as i32;

        ((power * multi).powf(exponent)
            * BOOST_BASE.powi(boost_level)
            * REBIRTH_BASE.powi(self.rebirths.min(i32::MAX as u64) as i32))
        .floor() as u64
    }

    pub fn handle_click(&mut self) -> u64 {
        self.click_times.push_back(Instant::now());
        self.manual_cps();
        let gain = self.click_value();
        self.add_reacts(gain);
        gain
    }

    pub fn manual_cps(&mut self) -> u64 {
        let now = Instant::now();
        self.click_times
            .retain(|clicked_at| now.duration_since(*clicked_at) < Duration::from_secs(1));
        self.click_times.len() as u64
    }

    pub fn auto_clickers(&self) -> u64 {
        self.upgrade(UpgradeKind::AutoClicker).level
    }

    pub fn total_cps(&mut self) -> u64 {
        self.manual_cps().saturating_add(self.auto_clickers())
    }

    pub fn count_per_second(&mut self) -> u64 {
        self.total_cps().saturating_mul(self.click_value())
    }

    pub fn auto_click_tick(&mut self) -> u64 {
        let gain = self.auto_clickers().saturating_mul(self.click_value());
        self.add_reacts(gain);
        gain
    }

    pub fn upgrade(&self, kind: UpgradeKind) -> &UpgradeState {
        &self.upgrades[kind.index()]
    }

    pub fn rebirth_upgrade(&self, kind: RebirthUpgradeKind) -> &UpgradeState {
        &self.rebirth_upgrades[kind.index()]
    }

    pub fn buy_upgrade(&mut self, kind: UpgradeKind) -> bool {
        let state = self.upgrade(kind);
        if self.count < state.cost {
            return false;
        }

        let cost = state.cost;
        let growth = upgrade_definition(kind).growth;
        self.count -= cost;
        let state = &mut self.upgrades[kind.index()];
        state.level = state.level.saturating_add(1);
        state.cost = state.cost.saturating_mul(growth);
        true
    }

    pub fn rebirth_threshold(&self) -> u64 {
        let multiplier = 3u64
            .checked_pow(self.rebirths.min(u32::MAX as u64) as u32)
            .unwrap_or(u64::MAX);
        100_000u64.saturating_mul(multiplier)
    }

    pub fn can_rebirth(&self) -> bool {
        self.earned >= self.rebirth_threshold()
    }

    pub fn points_gain(&self) -> u64 {
        points_for(self.earned).saturating_add(
            self.rebirth_upgrade(RebirthUpgradeKind::AiMarket)
                .level
                .saturating_mul(2),
        )
    }

    pub fn show_rebirth_popup(&self) -> bool {
        self.can_rebirth() && !self.dismissed_rebirth_popup
    }

    pub fn dismiss_rebirth_popup(&mut self) {
        self.dismissed_rebirth_popup = true;
    }

    pub fn reopen_rebirth_popup(&mut self) {
        self.dismissed_rebirth_popup = false;
    }

    pub fn do_rebirth(&mut self) -> Option<u64> {
        if !self.can_rebirth() {
            return None;
        }

        let points = self.points_gain();
        self.rebirth_points = self.rebirth_points.saturating_add(points);
        self.rebirths = self.rebirths.saturating_add(1);
        self.count = self
            .rebirth_upgrade(RebirthUpgradeKind::Investors)
            .level
            .saturating_mul(100);
        let headstart = self
            .rebirth_upgrade(RebirthUpgradeKind::Headstart)
            .level;
        self.earned = 0;
        self.upgrades = UpgradeKind::ALL.map(|kind| {
            let mut state = UpgradeState::from_definition(upgrade_definition(kind));
            if kind == UpgradeKind::AutoClicker {
                state.level = headstart;
            }
            state
        });
        self.dismissed_rebirth_popup = false;
        self.offline_gain = 0;
        self.click_times.clear();
        Some(points)
    }

    pub fn buy_rebirth_upgrade(&mut self, kind: RebirthUpgradeKind) -> bool {
        let state = self.rebirth_upgrade(kind);
        let definition = rebirth_upgrade_definition(kind);
        let at_max_level = match definition.max_level {
            Some(max_level) => state.level >= max_level,
            None => false,
        };
        if at_max_level || self.rebirth_points < state.cost {
            return false;
        }

        let cost = state.cost;
        self.rebirth_points -= cost;
        let state = &mut self.rebirth_upgrades[kind.index()];
        state.level = state.level.saturating_add(1);
        state.cost = state.cost.saturating_mul(definition.growth);
        true
    }

    pub fn apply_offline_gain(&mut self, away: Duration) -> u64 {
        if self.rebirth_upgrade(RebirthUpgradeKind::Offline).level == 0
            || self.auto_clickers() == 0
        {
            return 0;
        }

        let gain = (away.as_secs_f64()
            * self.auto_clickers() as f64
            * self.click_value() as f64)
            .floor() as u64;
        self.add_reacts(gain);
        self.offline_gain = gain;
        gain
    }

    pub fn reset_save(&mut self) {
        *self = Self::new();
    }

    fn add_reacts(&mut self, gain: u64) {
        self.count = self.count.saturating_add(gain);
        self.earned = self.earned.saturating_add(gain);
    }
}

pub fn format_upgrade_level(kind: UpgradeKind, level: u64) -> String {
    match kind {
        UpgradeKind::Exponent => format!("{:.1}", 1.0 + level.saturating_sub(1) as f64 / 10.0),
        _ => level.to_string(),
    }
}

pub fn format_rebirth_upgrade_level(kind: RebirthUpgradeKind, level: u64) -> String {
    match kind {
        RebirthUpgradeKind::Boost => {
            format!("x{:.2}", BOOST_BASE.powi(level.min(i32::MAX as u64) as i32))
        }
        RebirthUpgradeKind::Headstart => level.to_string(),
        RebirthUpgradeKind::Investors => {
            format!("+{} reacts", level.saturating_mul(100))
        }
        RebirthUpgradeKind::AiMarket => {
            format!("+{} points per rebirth", level.saturating_mul(2))
        }
        RebirthUpgradeKind::Offline if level == 0 => String::new(),
        RebirthUpgradeKind::Offline => {
            "earn whatever your auto clickers get while offline".to_string()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn clicks_add_reacts_and_record_manual_cps() {
            let mut game = ClickerGame::new();

            assert_eq!(game.handle_click(), 1);
            assert_eq!(game.count, 1);
            assert_eq!(game.earned, 1);
            assert_eq!(game.manual_cps(), 1);
        }

        #[test]
        fn buying_an_upgrade_spends_its_cost_and_changes_click_value() {
            let mut game = ClickerGame::new();
            game.count = 10;

            assert!(game.buy_upgrade(UpgradeKind::Power));
            assert_eq!(game.count, 0);
            assert_eq!(game.upgrade(UpgradeKind::Power).level, 2);
            assert_eq!(game.click_value(), 2);
        }

        #[test]
        fn rebirth_resets_run_upgrades_and_preserves_permanent_upgrades() {
            let mut game = ClickerGame::new();
            game.earned = 100_000;
            game.rebirth_upgrades[RebirthUpgradeKind::Headstart.index()].level = 2;
            game.rebirth_upgrades[RebirthUpgradeKind::Investors.index()].level = 1;

            assert_eq!(game.do_rebirth(), Some(3));
            assert_eq!(game.rebirths, 1);
            assert_eq!(game.rebirth_points, 3);
            assert_eq!(game.count, 100);
            assert_eq!(game.earned, 0);
            assert_eq!(game.auto_clickers(), 2);
            assert_eq!(game.upgrade(UpgradeKind::Power).level, 1);
        }

        #[test]
        fn offline_gains_require_the_offline_upgrade() {
            let mut game = ClickerGame::new();
            game.upgrades[UpgradeKind::AutoClicker.index()].level = 1;

            assert_eq!(game.apply_offline_gain(Duration::from_secs(10)), 0);
            game.rebirth_upgrades[RebirthUpgradeKind::Offline.index()].level = 1;
            assert_eq!(game.apply_offline_gain(Duration::from_secs(10)), 10);
            assert_eq!(game.count, 10);
        }
    }
}
