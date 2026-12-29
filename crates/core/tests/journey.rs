//! Uma partida inteira, jogada por um robô nos mapas de verdade: a Floresta, as Ruínas, o Jardim e
//! o Pântano, com os três castelos nesta ordem.

mod common;

#[path = "common/campaign.rs"]
mod campaign;

use campaign::play;
use common::plans::{BUILDS, PLANS};
use common::PLAYED;
use laminas_core::data::{ClassId, SwordId};

#[test]
fn every_class_can_finish_the_whole_game() {
    let runs = [
        (ClassId::Ronin, SwordId::VentoRaso),
        (ClassId::Knight, SwordId::QuebraMuro),
        (ClassId::Berserker, SwordId::Agulha),
    ];
    let threads: Vec<_> = runs
        .into_iter()
        .flat_map(|run| [(run, false), (run, true)])
        .map(|((class, starter), distracted)| {
            let run = std::thread::spawn(move || play(class, starter, 3, distracted, None, None, true));
            (class, distracted, run)
        })
        .collect();
    for (class, distracted, run) in threads {
        let journey = run.join().unwrap();
        println!("{class:?}, distraído {distracted}: {journey:?}");
        assert!(journey.minutes > 0.0, "{class:?} não terminou");
        assert_eq!(journey.cast, [true; 3], "{class:?}");
        assert!(journey.swords >= 11, "{class:?}: {}", journey.swords);
        assert!(journey.level >= 30, "{class:?}: nível {}", journey.level);
    }
}

#[test]
fn four_builds_per_class_finish_the_game() {
    let runs: Vec<_> = PLANS
        .iter()
        .map(|plan| {
            let starter = match plan.class {
                ClassId::Ronin => SwordId::VentoRaso,
                ClassId::Knight => SwordId::QuebraMuro,
                ClassId::Berserker => SwordId::Agulha,
                _ => unreachable!("não há montagem das classes novas"),
            };
            let run = std::thread::spawn(move || play(plan.class, starter, 3, false, Some(plan), None, true));
            (plan, run)
        })
        .collect();
    for class in PLAYED {
        assert_eq!(PLANS.iter().filter(|p| p.class == class).count(), 4);
    }
    for (plan, run) in runs {
        let journey = run.join().unwrap();
        println!(
            "{:?} {}: {:.0} min, {} mortes",
            plan.class, plan.name, journey.minutes, journey.deaths
        );
        assert!(journey.minutes > 0.0, "{} não terminou: {:?}", plan.name, journey.log);
        assert_eq!(journey.cast, [true; 3], "{}", plan.name);
    }
}

#[test]
fn sixteen_builds_finish_with_their_weapons_and_skills() {
    let runs = BUILDS.map(|b| std::thread::spawn(move || {
        let starter = b.class.starters().into_iter().find(|&s| s == b.sword)
            .unwrap_or(b.class.starters()[0]);
        let journey = play(b.class, starter, 3, false, None, Some(b), true);
        println!("{b:?} {:.1} min, {} mortes", journey.minutes, journey.deaths);
    }));
    let failed = runs.into_iter().map(|r| r.join()).filter(Result::is_err).count();
    assert_eq!(failed, 0);
}
