//! Os nomes dos golpes de cada espada.

use laminas_core::data::{SwordId, SwordKind};

/// O golpe final.
pub fn finisher(sword: SwordId) -> &'static str {
    match sword {
        SwordId::VentoRaso => "Última carta",
        SwordId::QuebraMuro => "Queda do muro",
        SwordId::Agulha => "Arremate",
        SwordId::LuaPartida => "Eclipse",
        SwordId::EspinhoDaRainha => "Coroa de espinhos",
        SwordId::Juramento => "Palavra cumprida",
        SwordId::UltimaGota => "Sede saciada",
        SwordId::Presa => "Última dose",
        SwordId::FioDaForja => "Têmpera",
        SwordId::Aticador => "Brasa viva",
        SwordId::LancaDoPortao => "Portão fechado",
        SwordId::Podadeira => "Poda",
        SwordId::FerraoRubro => "Ferroada",
        SwordId::HasteCarmesim => "Colheita",
        SwordId::LinguaBifida => "Dupla mordida",
        SwordId::Mandibula => "Mastigada",
        SwordId::CaudaLonga => "Chicotada",
        SwordId::DuasIrmas => "Reencontro",
        SwordId::FimDeTarde => "Último raio",
        SwordId::VelaDeOsso => "Vela apagada",
        SwordId::CaminhoLongo => "Fim da estrada",
        SwordId::MaosVazias => "Palma aberta",
    }
}

/// O que um toque no pesado faz depois de um e de dois golpes leves.
pub fn branches(kind: SwordKind) -> [&'static str; 2] {
    match kind {
        SwordKind::Katana => ["Saque: empurra longe", "Giro: corta em volta"],
        SwordKind::Greatsword => ["Ombrada: interrompe", "Salto: cai com força"],
        SwordKind::Rapier => ["Recuo: fere e se afasta", "Trinca: três estocadas"],
        SwordKind::Lance => ["Varrida: afasta todos", "Carga: atravessa a fila"],
        SwordKind::Daggers => ["Salto: passa por cima", "Giro: corta com as duas"],
        SwordKind::Bow => ["Chute: afasta", "Leque: três flechas"],
        SwordKind::Staff => ["Orbe: fica girando", "Onda: fere em volta"],
        SwordKind::Pole => ["Vara: salta longe", "Giro: segura vários"],
        SwordKind::Fists => ["Joelhada: avança", "Sequência: quatro socos"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_move_fits_on_the_pause_table() {
        let font = crate::font::for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        for id in SwordId::ALL {
            for what in branches(data.sword(id).kind) {
                assert!(font.width(what) <= 176, "{what}");
                assert!(what.chars().all(|c| font.has(c)), "{what}");
            }
        }
        // Cada família nova tem os seus dois combos, e não os de outra.
        let all = [
            SwordKind::Katana,
            SwordKind::Greatsword,
            SwordKind::Rapier,
            SwordKind::Lance,
            SwordKind::Daggers,
            SwordKind::Bow,
            SwordKind::Staff,
            SwordKind::Pole,
            SwordKind::Fists,
        ];
        for (i, &kind) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|&k| branches(k) != branches(kind)), "{kind:?}");
        }
    }
}
