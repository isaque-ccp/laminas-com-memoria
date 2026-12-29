//! As montagens que os testes de equilíbrio levam para as lutas e para a partida inteira: quatro por
//! classe, com as seis do desenho entre elas.

use laminas_core::data::ClassId;
use laminas_core::modifier::ModId::{self, *};
use laminas_core::skill::SkillId::{self, *};

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub name: &'static str,
    pub class: ClassId,
    /// Os três espaços. O primeiro é sempre da classe, que é o que se escolhe na criação. O terceiro é
    /// uma universal de uma arma que o robô da partida inteira chega a dominar.
    pub skills: [SkillId; 3],
    /// Os modificadores na ordem em que são escolhidos, com o espaço de cada um.
    pub mods: [(ModId, usize); 6],
    /// Se as cargas vão para os dois primeiros espaços em turnos, e não só para o primeiro.
    pub turns: bool,
}

const fn plan(
    name: &'static str,
    class: ClassId,
    skills: [SkillId; 3],
    mods: [(ModId, usize); 6],
    turns: bool,
) -> Plan {
    Plan {
        name,
        class,
        skills,
        mods,
        turns,
    }
}

use ClassId::{Berserker, Knight, Ronin};

#[rustfmt::skip]
pub const PLANS: [Plan; 12] = [
    plan(
        "Risco + Leque + Brasa",
        Ronin,
        [Risco, Roda, PassoCortante],
        [(Leque, 0), (Pavio, 1), (Brasa, 0), (Sangria, 2), (Peconha, 1), (Retorno, 0)],
        false,
    ),
    plan(
        "Risco + Retorno + Peçonha",
        Ronin,
        [Risco, Roda, Investida],
        [(Retorno, 0), (Brasa, 1), (Peconha, 0), (Sangria, 2), (Pavio, 1), (Leque, 2)],
        false,
    ),
    plan(
        "Roda + Pavio + Sangria",
        Ronin,
        [Roda, Risco, MareRubra],
        [(Pavio, 0), (Brasa, 1), (Sangria, 0), (Peconha, 2), (Leque, 1), (Retorno, 1)],
        false,
    ),
    plan(
        "Passo + Sangria, Risco",
        Ronin,
        [Roda, PassoCortante, Risco],
        [(Pavio, 0), (Sangria, 1), (Brasa, 0), (Retorno, 2), (Peconha, 2), (Leque, 2)],
        true,
    ),
    plan(
        "Desafio + Pavio, Badalada + Brasa",
        Knight,
        [Desafio, Badalada, MareRubra],
        [(Pavio, 0), (Brasa, 1), (Sangria, 0), (Peconha, 2), (Leque, 2), (Retorno, 2)],
        true,
    ),
    plan(
        "Badalada + Pavio + Brasa",
        Knight,
        [Badalada, Desafio, MareRubra],
        [(Pavio, 0), (Sangria, 1), (Brasa, 0), (Peconha, 2), (Leque, 2), (Retorno, 2)],
        false,
    ),
    plan(
        "Desafio + Sangria, Passo",
        Knight,
        [Desafio, PassoCortante, Badalada],
        [(Sangria, 0), (Brasa, 1), (Pavio, 0), (Peconha, 2), (Leque, 2), (Retorno, 2)],
        true,
    ),
    plan(
        "Badalada, Lâmina + Retorno",
        Knight,
        [Badalada, LaminaRubra, Investida],
        [(Pavio, 0), (Retorno, 1), (Peconha, 0), (Leque, 2), (Brasa, 1), (Sangria, 2)],
        true,
    ),
    plan(
        "Lâmina Rubra + Sangria",
        Berserker,
        [LaminaRubra, Machadada, MareRubra],
        [(Sangria, 0), (Pavio, 1), (Retorno, 0), (Brasa, 2), (Peconha, 1), (Leque, 0)],
        false,
    ),
    plan(
        "Machadada + Pavio, Risco",
        Berserker,
        [Machadada, Risco, MareRubra],
        [(Pavio, 0), (Leque, 1), (Brasa, 0), (Sangria, 2), (Peconha, 2), (Retorno, 1)],
        true,
    ),
    plan(
        "Lâmina + Retorno + Brasa",
        Berserker,
        [LaminaRubra, Machadada, MilPontos],
        [(Retorno, 0), (Peconha, 1), (Brasa, 0), (Sangria, 2), (Pavio, 1), (Leque, 0)],
        false,
    ),
    plan(
        "Machadada + Pavio + Peçonha",
        Berserker,
        [Machadada, LaminaRubra, Investida],
        [(Pavio, 0), (Sangria, 1), (Peconha, 0), (Brasa, 2), (Retorno, 1), (Leque, 1)],
        false,
    ),
];

use laminas_core::data::{ClassId::{Assassin, Archer, Mage, Monk}, SwordId::{self, *}};

/// As montagens do desenho. Só entram no rodízio as skills indicadas.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub class: ClassId,
    pub sword: SwordId,
    pub skills: &'static [SkillId],
    pub mods: &'static [ModId],
}

const fn build(class: ClassId, sword: SwordId, skills: &'static [SkillId], mods: &'static [ModId]) -> Build {
    Build { class, sword, skills, mods }
}

pub const BUILDS: [Build; 16] = [
    build(Assassin, DuasIrmas, &[Kunai], &[Leque, Brasa]),
    build(Assassin, QuebraMuro, &[PassoSombrio], &[Sangria]),
    build(Assassin, FimDeTarde, &[ChuvaDeFlechas], &[Pavio]),
    build(Assassin, MaosVazias, &[MilPontos], &[Peconha]),
    build(Archer, FimDeTarde, &[TiroRecuado], &[Retorno, Peconha]),
    build(Archer, FimDeTarde, &[ChuvaDeFlechas], &[Pavio]),
    build(Archer, VelaDeOsso, &[SerpenteViva], &[Brasa]),
    build(Archer, LancaDoPortao, &[Risco], &[Leque]),
    build(Mage, VelaDeOsso, &[BolaDeFogo, PrisaoDeGelo, Crescente], &[]),
    build(Mage, VelaDeOsso, &[BolaDeFogo], &[Leque, Brasa]),
    build(Mage, QuebraMuro, &[Tremor, Roda, Machadada], &[]),
    build(Mage, DuasIrmas, &[MareRubra, LaminaRubra], &[]),
    build(Monk, MaosVazias, &[CemPunhos], &[]),
    build(Monk, CaminhoLongo, &[PalmaDeVento], &[Retorno]),
    build(Monk, VelaDeOsso, &[PrisaoDeGelo, BolaDeFogo], &[Pavio]),
    build(Monk, LancaDoPortao, &[Desafio, Badalada], &[]),
];
