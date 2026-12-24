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
        // Os golpes emprestados até as tarefas 3 e 4.
        SwordKind::Daggers => ["Salto: cai com força", "Giro: corta em volta"],
        SwordKind::Pole => ["Salto: cai com força", "Varrida: afasta todos"],
        SwordKind::Fists => ["Ombrada: interrompe", "Trinca: três estocadas"],
        SwordKind::Bow => ["Flecha forte", "Flecha forte"],
        SwordKind::Staff => ["Orbe forte", "Orbe forte"],
    }
}
