//! Optional automatic flask decision module.
//!
//! This module is deliberately inert by default. It only evaluates whether a
//! configured flask threshold has been crossed; it does not read game memory
//! and does not synthesize keyboard input. Live inputs are optional so an
//! unreadable or unverified value is always treated as unknown and fails closed.

use serde::{Deserialize, Serialize};

const DEFAULT_TRIGGER_PERCENT: u8 = 50;
const DEFAULT_MIN_INTERVAL_MS: u64 = 1_500;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct AutoFlaskConfig {
    /// Master switch. Must remain false for fresh installs.
    pub enabled: bool,
    pub life_enabled: bool,
    pub life_threshold_percent: u8,
    pub life_key: String,
    pub mana_enabled: bool,
    pub mana_threshold_percent: u8,
    pub mana_key: String,
    /// Minimum interval between decisions for the same flask slot.
    pub min_interval_ms: u64,
}

impl Default for AutoFlaskConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            life_enabled: false,
            life_threshold_percent: DEFAULT_TRIGGER_PERCENT,
            life_key: "1".to_string(),
            mana_enabled: false,
            mana_threshold_percent: 35,
            mana_key: "2".to_string(),
            min_interval_ms: DEFAULT_MIN_INTERVAL_MS,
        }
    }
}

impl AutoFlaskConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(1..=99).contains(&self.life_threshold_percent)
            || !(1..=99).contains(&self.mana_threshold_percent)
        {
            return Err("药剂触发百分比必须在 1 到 99 之间");
        }
        if self.min_interval_ms < 250 || self.min_interval_ms > 30_000 {
            return Err("药剂触发间隔必须在 250 到 30000 毫秒之间");
        }
        if !valid_slot(&self.life_key) || !valid_slot(&self.mana_key) {
            return Err("药剂快捷键仅支持 1 到 5");
        }
        Ok(())
    }
}

fn valid_slot(slot: &str) -> bool {
    matches!(slot, "1" | "2" | "3" | "4" | "5")
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResourcePercent {
    pub current: u64,
    pub maximum: u64,
}

impl ResourcePercent {
    pub fn percent(self) -> Option<u8> {
        if self.maximum == 0 || self.current > self.maximum {
            return None;
        }
        Some(((self.current as u128 * 100 / self.maximum as u128).min(100)) as u8)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum FlaskKind {
    Life,
    Mana,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlaskTrigger {
    pub kind: FlaskKind,
    pub key: String,
    pub observed_percent: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlaskReadiness {
    /// None means the charge state was not positively verified.
    pub life_has_charges: Option<bool>,
    /// None means the charge state was not positively verified.
    pub mana_has_charges: Option<bool>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlaskClock {
    pub now_ms: u64,
    pub last_life_trigger_ms: Option<u64>,
    pub last_mana_trigger_ms: Option<u64>,
}

/// Returns candidate triggers only. Missing/unverified resource or charge data
/// never triggers. Callers must not synthesize input from these candidates.
pub fn evaluate(
    config: &AutoFlaskConfig,
    life: Option<ResourcePercent>,
    mana: Option<ResourcePercent>,
    readiness: FlaskReadiness,
    clock: FlaskClock,
) -> Vec<FlaskTrigger> {
    if !config.enabled || config.validate().is_err() {
        return Vec::new();
    }

    let mut triggers = Vec::with_capacity(2);

    if config.life_enabled && readiness.life_has_charges == Some(true) {
        if let Some(percent) = life.and_then(ResourcePercent::percent) {
            let ready = clock.last_life_trigger_ms
                .map(|last| clock.now_ms.saturating_sub(last) >= config.min_interval_ms)
                .unwrap_or(true);
            if ready && percent <= config.life_threshold_percent {
                triggers.push(FlaskTrigger {
                    kind: FlaskKind::Life,
                    key: config.life_key.clone(),
                    observed_percent: percent,
                });
            }
        }
    }

    if config.mana_enabled && readiness.mana_has_charges == Some(true) {
        if let Some(percent) = mana.and_then(ResourcePercent::percent) {
            let ready = clock.last_mana_trigger_ms
                .map(|last| clock.now_ms.saturating_sub(last) >= config.min_interval_ms)
                .unwrap_or(true);
            if ready && percent <= config.mana_threshold_percent {
                triggers.push(FlaskTrigger {
                    kind: FlaskKind::Mana,
                    key: config.mana_key.clone(),
                    observed_percent: percent,
                });
            }
        }
    }

    triggers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> AutoFlaskConfig {
        AutoFlaskConfig {
            enabled: true,
            life_enabled: true,
            mana_enabled: true,
            ..AutoFlaskConfig::default()
        }
    }

    fn ready_both() -> FlaskReadiness {
        FlaskReadiness {
            life_has_charges: Some(true),
            mana_has_charges: Some(true),
        }
    }

    #[test]
    fn disabled_by_default_and_never_triggers() {
        let config = AutoFlaskConfig::default();
        assert!(!config.enabled);
        assert!(evaluate(
            &config,
            Some(ResourcePercent { current: 1, maximum: 100 }),
            Some(ResourcePercent { current: 1, maximum: 100 }),
            ready_both(),
            FlaskClock::default(),
        ).is_empty());
    }

    #[test]
    fn triggers_only_below_configured_thresholds_with_charges() {
        let triggers = evaluate(
            &sample_config(),
            Some(ResourcePercent { current: 40, maximum: 100 }),
            Some(ResourcePercent { current: 30, maximum: 100 }),
            FlaskReadiness { life_has_charges: Some(true), mana_has_charges: Some(false) },
            FlaskClock::default(),
        );
        assert_eq!(triggers.len(), 1);
        assert_eq!(triggers[0].kind, FlaskKind::Life);
        assert_eq!(triggers[0].key, "1");
    }

    #[test]
    fn unknown_resource_or_charge_state_never_triggers() {
        let unknown = FlaskReadiness::default();
        assert!(evaluate(
            &sample_config(),
            Some(ResourcePercent { current: 1, maximum: 100 }),
            Some(ResourcePercent { current: 1, maximum: 100 }),
            unknown,
            FlaskClock::default(),
        ).is_empty());

        // Unknown life data blocks only the life slot; the independently valid mana
        // sample must not be mistaken for an unknown resource.
        let mana_only = evaluate(
            &sample_config(),
            None,
            Some(ResourcePercent { current: 1, maximum: 100 }),
            ready_both(),
            FlaskClock::default(),
        );
        assert_eq!(mana_only.len(), 1);
        assert_eq!(mana_only[0].kind, FlaskKind::Mana);

        // Unknown mana data blocks the mana slot while the valid life slot remains eligible.
        let life_only = evaluate(
            &sample_config(),
            Some(ResourcePercent { current: 1, maximum: 100 }),
            None,
            ready_both(),
            FlaskClock::default(),
        );
        assert_eq!(life_only.len(), 1);
        assert_eq!(life_only[0].kind, FlaskKind::Life);
    }

    #[test]
    fn respects_per_slot_minimum_interval() {
        let triggers = evaluate(
            &sample_config(),
            Some(ResourcePercent { current: 40, maximum: 100 }),
            Some(ResourcePercent { current: 100, maximum: 100 }),
            ready_both(),
            FlaskClock {
                now_ms: 2_000,
                last_life_trigger_ms: Some(1_000),
                last_mana_trigger_ms: None,
            },
        );
        assert!(triggers.is_empty());
    }

    #[test]
    fn rejects_invalid_thresholds_and_slots() {
        let mut config = sample_config();
        config.life_threshold_percent = 100;
        assert!(config.validate().is_err());
        config.life_threshold_percent = 50;
        config.life_key = "F1".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn invalid_resource_values_are_ignored() {
        assert_eq!(ResourcePercent { current: 0, maximum: 0 }.percent(), None);
        assert_eq!(ResourcePercent { current: 101, maximum: 100 }.percent(), None);
    }
}
