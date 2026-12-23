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
    }
}

/// O que um toque no pesado faz depois de um e de dois golpes leves.
pub fn branches(kind: SwordKind) -> [&'static str; 2] {
    match kind {
        SwordKind::Katana => ["Saque: empurra longe", "Giro: corta em volta"],
        SwordKind::Greatsword => ["Ombrada: interrompe", "Salto: cai com força"],
        SwordKind::Rapier => ["Recuo: fere e se afasta", "Trinca: três estocadas"],
    }
}
