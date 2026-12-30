mod common;

#[path = "common/campaign.rs"]
mod campaign;

use campaign::{Trip, pace};
use laminas_core::data::ClassId;

#[test]
fn the_trail_and_the_three_lairs_lead_to_bragar_at_the_expected_levels() {
    std::thread::scope(|scope| {
        for class in ClassId::ALL {
            scope.spawn(move || {
                for seed in [3, 17, 42] {
                    for trip in [Trip::Trail, Trip::Detours] {
                        let run = pace(class, seed, trip);
                        let [fortress, bragar] = run.arrival;
                        println!("{class:?} {seed} {trip:?} Fortaleza {fortress}, Bragar {bragar}, {} mortes", run.deaths);
                        let expected = if trip == Trip::Trail { 8..=9 } else { 10..=10 };
                        assert!(expected.contains(&bragar), "{class:?} {seed} {trip:?}: {fortress} → {bragar}");
                    }
                }
            });
        }
    });
}
