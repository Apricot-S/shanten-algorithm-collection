use common::{ShantenCalculator, TileCounts};
use xiangting::{PlayerCount, calculate_replacement_number};

/// Benchmark adapter for the `xiangting` crate.
pub struct Xiangting;

impl ShantenCalculator for Xiangting {
    fn new() -> Self {
        Self
    }

    fn calculate_shanten(&self, hand: &TileCounts) -> i8 {
        let replacement_number = calculate_replacement_number(hand, PlayerCount::Four)
            .expect("expected a valid four-player hand")
            .standard;
        i8::try_from(replacement_number).expect("replacement number must fit in i8") - 1
    }
}

common::shanten_tests!(Xiangting, ignore = ["incomplete_hand"]);
