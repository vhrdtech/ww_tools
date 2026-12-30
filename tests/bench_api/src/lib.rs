//! Test API of `ww`'s integration tests: levels that programs arm (SRV-122), and a temperature to write (CLT-134).
#![cfg_attr(not(feature = "std"), no_std)]

use ww_api::prelude::*;
use ww_si::origins::Celsius;
use ww_si::prefix::One;
use ww_si::units::Kelvin;
use ww_si::{Fixed, Point};

/// A test bench.
#[ww_api_root]
pub trait Bench {
    ww_impl!(motor: Motor);
    ww_impl!(oven: Oven);
}

/// Moves by itself, so it needs a program. It waits an hour for a ping: longer than any test runs.
#[ww_trait]
#[lifecycle(hold = required, time = "3600 s")]
#[effect(actuate)]
pub trait Motor {
    /// Who watches it.
    ww_impl!(arming: ww_arming::Arming);
    /// Bridge on
    #[safe(false)]
    property!(rw enabled: bool);
}

/// Goes safe soon after its program is gone, for `ww lifecycle test`.
#[ww_trait]
#[lifecycle(hold = optional, time = "2 s")]
#[effect(actuate)]
pub trait Oven {
    /// Who watches it.
    ww_impl!(arming: ww_arming::Arming);
    /// Heater on
    #[safe(false)]
    property!(rw heating: bool);
    /// Temperature to reach
    #[effect(edit)]
    property!(rw setpoint: Point<Celsius, Fixed<Kelvin, One, i16>>);
}
