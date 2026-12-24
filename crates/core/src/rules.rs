//! A regra de cada classe. Cada momento da luta tem a sua função, para uma ascendência poder trocar
//! uma delas sem refazer a classe. Todas estão neutras até a tarefa 2.
//!
//! - Assassino (Abertura): `rule_dodge` abre a janela, `rule_landed` prepara o golpe e `rule_start`
//!   o gasta.
//! - Arqueiro (Olho de Falcão): `rule_aim`, pela distância até o alvo.
//! - Mago (Ressonância): `rule_start`, pela última skill usada.
//! - Monge (Ki): `rule_landed` junta, `rule_ready` e `rule_pay` gastam e `rule_hurt` tira.
//!
//! `rule_step` conta o tempo das janelas de todos.

use crate::enemy::Enemy;
use crate::math::Vec2;
use crate::player::{Move, Player};
use crate::skill::SkillId;
use crate::strike::Blow;

/// O Ki que paga uma skill.
pub const MAX_KI: u8 = 5;

/// De que tipo é um golpe, para o Ki contar a variedade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike {
    Light,
    Heavy,
    /// Pesado no meio de um combo.
    Combo,
    /// Contra-ataque.
    Counter,
    Skill,
}

impl Strike {
    pub fn of(mv: Move) -> Self {
        match mv {
            // O golpe de troca conta como um leve.
            Move::Light(_) | Move::Transition => Strike::Light,
            Move::Heavy | Move::Finisher => Strike::Heavy,
            Move::Branch(_) => Strike::Combo,
            Move::Counter => Strike::Counter,
            Move::Skill(_) => Strike::Skill,
        }
    }
}

/// O que as regras guardam durante a luta. Descansar e cair zeram tudo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    /// Assassino: passos que o golpe preparado ainda espera.
    pub opening: u32,
    /// Assassino: passos que restam depois de uma esquiva para um acerto preparar o golpe.
    pub after_dodge: u32,
    /// Mago: a última skill usada e os passos em que ela ainda conta.
    pub last_skill: Option<(SkillId, u32)>,
    /// Monge: o Ki, o tipo do último acerto e a soma do dano base das armas que o encheram.
    pub ki: u8,
    pub last_strike: Option<Strike>,
    pub ki_power: f32,
}

/// Um golpe encostando em um alvo. A distância é do jogador até o ponto tocado, e `dir`, para onde o
/// golpe vai.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub(crate) struct Landing<'a> {
    pub enemy: &'a Enemy,
    pub distance: f32,
    pub dir: Vec2,
}

// A tarefa 2 preenche os corpos e tira isto.
#[allow(unused_variables)]
impl Player {
    /// A cada passo.
    pub(crate) fn rule_step(&mut self) {}

    /// Uma esquiva começou.
    pub(crate) fn rule_dodge(&mut self) {}

    /// Um golpe ou uma skill começa. Devolve quanto multiplica o dano, a postura e os efeitos dele.
    pub(crate) fn rule_start(&mut self, strike: Strike, skill: Option<SkillId>) -> f32 {
        1.0
    }

    /// Antes de o golpe tirar vida: pode mudar a força dele por causa do alvo.
    pub(crate) fn rule_aim(&self, blow: &mut Blow, hit: Landing) {}

    /// O golpe acertou.
    pub(crate) fn rule_landed(&mut self, blow: &Blow, hit: Landing) {}

    /// Se uma skill pode sair sem carga nenhuma. Quando pode, `rule_pay` tem de pagá-la.
    pub fn rule_ready(&self) -> bool {
        false
    }

    /// Uma skill vai gastar uma carga. Com `Some`, a regra paga no lugar dela, e o valor é a força
    /// média das armas que a juntaram, como a de uma carga.
    pub(crate) fn rule_pay(&mut self) -> Option<f32> {
        None
    }

    /// O jogador levou um golpe.
    pub(crate) fn rule_hurt(&mut self) {}
}
