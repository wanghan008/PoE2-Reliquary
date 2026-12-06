//! Fail-closed boundary between a future game-state reader and auto-flask logic.
//!
//! This module does not attach to the game or read process memory. It validates
//! snapshots supplied by a separately audited reader. Values are usable only
//! when their layout is explicitly verified for the exact client version and
//! the sample is recent. Unknown, stale, malformed, or version-mismatched data
//! remains unavailable.

use serde::{Deserialize, Serialize};

use crate::auto_flask::{FlaskReadiness, ResourcePercent};

/// A single resource pool as observed by a candidate read-only provider.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct VitalReading {
    pub current: Option<u64>,
    pub maximum: Option<u64>,
    pub client_version: Option<String>,
    /// Set only after the field layout has been verified against the HUD.
    pub layout_verified: bool,
    pub observed_at_ms: Option<u64>,
}

impl VitalReading {
    pub fn validated(
        &self,
        expected_client_version: &str,
        now_ms: u64,
        max_age_ms: u64,
    ) -> Option<ResourcePercent> {
        if !self.layout_verified
            || expected_client_version.trim().is_empty()
            || self.client_version.as_deref() != Some(expected_client_version)
        {
            return None;
        }

        let observed_at = self.observed_at_ms?;
        if now_ms.saturating_sub(observed_at) > max_age_ms || observed_at > now_ms {
            return None;
        }

        let current = self.current?;
        let maximum = self.maximum?;
        if maximum == 0 || current > maximum {
            return None;
        }

        Some(ResourcePercent { current, maximum })
    }
}

/// Charge state is intentionally independent from life/mana pool validation.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChargeReading {
    pub has_charges: Option<bool>,
    pub client_version: Option<String>,
    /// Must remain false until the actual flask-slot field is reverse-checked.
    pub layout_verified: bool,
}

impl ChargeReading {
    pub fn validated(&self, expected_client_version: &str) -> Option<bool> {
        if !self.layout_verified
            || expected_client_version.trim().is_empty()
            || self.client_version.as_deref() != Some(expected_client_version)
        {
            return None;
        }
        self.has_charges
    }
}

/// One immutable reader sample. It is safe to pass its outputs to the pure
/// decision module; it is not evidence that a live reader exists yet.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutoFlaskLiveSnapshot {
    pub client_version: Option<String>,
    pub process_id: Option<u32>,
    pub sampled_at_ms: Option<u64>,
    pub life: VitalReading,
    pub mana: VitalReading,
    pub life_flask: ChargeReading,
    pub mana_flask: ChargeReading,
}

impl AutoFlaskLiveSnapshot {
    pub fn evaluation_inputs(
        &self,
        now_ms: u64,
        max_age_ms: u64,
    ) -> (Option<ResourcePercent>, Option<ResourcePercent>, FlaskReadiness) {
        let Some(version) = self.client_version.as_deref() else {
            return (None, None, FlaskReadiness::default());
        };

        (
            self.life.validated(version, now_ms, max_age_ms),
            self.mana.validated(version, now_ms, max_age_ms),
            FlaskReadiness {
                life_has_charges: self.life_flask.validated(version),
                mana_has_charges: self.mana_flask.validated(version),
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_vital(current: u64, maximum: u64) -> VitalReading {
        VitalReading {
            current: Some(current),
            maximum: Some(maximum),
            client_version: Some("0.4.0".into()),
            layout_verified: true,
            observed_at_ms: Some(9_500),
        }
    }

    #[test]
    fn accepts_only_verified_fresh_matching_samples() {
        assert_eq!(
            valid_vital(45, 100).validated("0.4.0", 10_000, 1_000),
            Some(ResourcePercent { current: 45, maximum: 100 })
        );
        assert!(valid_vital(45, 100).validated("0.4.1", 10_000, 1_000).is_none());
        assert!(valid_vital(45, 100).validated("0.4.0", 11_000, 1_000).is_none());
    }

    #[test]
    fn rejects_unverified_or_malformed_values() {
        let mut reading = valid_vital(45, 100);
        reading.layout_verified = false;
        assert!(reading.validated("0.4.0", 10_000, 1_000).is_none());

        assert!(valid_vital(101, 100).validated("0.4.0", 10_000, 1_000).is_none());
        assert!(valid_vital(0, 0).validated("0.4.0", 10_000, 1_000).is_none());
        assert!(valid_vital(45, 100).validated("0.4.0", 9_000, 1_000).is_none());
    }

    #[test]
    fn charge_state_requires_its_own_verified_layout() {
        let reading = ChargeReading {
            has_charges: Some(true),
            client_version: Some("0.4.0".into()),
            layout_verified: false,
        };
        assert_eq!(reading.validated("0.4.0"), None);
    }

    #[test]
    fn incomplete_snapshot_fails_closed() {
        let snapshot = AutoFlaskLiveSnapshot::default();
        let (life, mana, charges) = snapshot.evaluation_inputs(10_000, 1_000);
        assert!(life.is_none());
        assert!(mana.is_none());
        assert_eq!(charges, FlaskReadiness::default());
    }

    #[test]
    fn validates_life_mana_and_charges_independently() {
        let snapshot = AutoFlaskLiveSnapshot {
            client_version: Some("0.4.0".into()),
            process_id: Some(1234),
            sampled_at_ms: Some(9_500),
            life: valid_vital(40, 100),
            mana: valid_vital(20, 100),
            life_flask: ChargeReading {
                has_charges: Some(true),
                client_version: Some("0.4.0".into()),
                layout_verified: true,
            },
            mana_flask: ChargeReading {
                has_charges: Some(false),
                client_version: Some("0.4.0".into()),
                layout_verified: true,
            },
        };
        let (life, mana, charges) = snapshot.evaluation_inputs(10_000, 1_000);
        assert_eq!(life, Some(ResourcePercent { current: 40, maximum: 100 }));
        assert_eq!(mana, Some(ResourcePercent { current: 20, maximum: 100 }));
        assert_eq!(charges.life_has_charges, Some(true));
        assert_eq!(charges.mana_has_charges, Some(false));
    }
}
