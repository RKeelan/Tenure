//! What the switches of the ruleset select. Every switch has its default value, since nothing sets
//! one in a run.

use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::switch::{SwitchCondition, Switched};

/// Whether something with this condition on a switch is there.
pub(crate) fn is_in_force(ruleset: &Ruleset, when: Option<&SwitchCondition>) -> bool {
    when.is_none_or(|when| {
        let switch = ruleset.mechanisms.time.switches.get(when.switch.as_str());
        switch.is_some_and(|switch| when.values.contains(&switch.default))
    })
}

/// What a value that may depend on a switch is.
pub(crate) fn value<'a, T>(ruleset: &Ruleset, switched: &'a Switched<T>) -> Option<&'a T> {
    let switch = switched.switch();
    let switch = switch.and_then(|id| ruleset.mechanisms.time.switches.get(id.as_str()));
    switched.get(switch.map_or("", |switch| switch.default.as_str()))
}
