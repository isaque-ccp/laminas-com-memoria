use std::sync::Arc;

use crate::ailment::Feed;
use crate::ascent::{Ascent, BRANCHES, Deed};
use crate::boon::Boon;
use crate::branch::Branch;
use crate::charmed::CharmedState;
use crate::combat::{PostureHit, Push, Shape};
use crate::data::{ClassId, GameData, SwordDef, SwordId, SwordKind};
use crate::deeds_b::DeedsBState;
use crate::enemy::EntityId;
use crate::finish;
use crate::flask::{DRINK_SPEED, DRINK_STEPS, Flask, FlaskKind, Sip};
use crate::gear::{AffixKind, Effect, Gear, GearId};
use crate::input::Input;
use crate::loadout::Loadout;
use crate::loot::Bonus;
use crate::map::Map;
use crate::modifier::ModId;
use crate::math::{Dir8, Rng, TICK_RATE, Vec2, ticks, vec2};
use crate::pillar::PillarState;
use crate::progress::SwordProgress;
use crate::relic::RelicState;
use crate::rules::{Rule, Strike};
use crate::soul::{FULL_MOON, Gift, Soul, charge_level};
use crate::skill::SkillId;
use crate::strike::Outfit;
use crate::tree::NodeId;
use crate::ward::Warding;
use crate::world::Event;

pub(crate) const WALK_SPEED: f32 = 80.0;
pub const DODGE_DISTANCE: f32 = 56.0;
pub const DODGE_S: f32 = 0.35;
const DODGE_SAFE_S: f32 = 0.2;
const DODGE_COST: f32 = 20.0;
/// Primeiros passos da esquiva em que escapar de um golpe a torna perfeita.
const DODGE_PERFECT: u32 = 8;
/// Quanto dura o golpe afiado que a esquiva perfeita dá, e quanto ele vale.
const FOCUS_S: f32 = 2.0;
pub(crate) const FOCUS_POWER: f32 = 1.5;
/// Soltar o pesado antes disso, no meio de um combo, solta o golpe do combo em vez da carga.
const TAP: u32 = 10;
const HEAVY_COST: f32 = 25.0;
/// Parte da vida máxima que o pesado da Última Gota gasta.
const BLOOD_COST: f32 = 0.08;
/// O que as gotas trazem além da vida gasta, em parte da vida máxima.
const BLOOD_GAIN: f32 = 0.04;
pub(crate) const BLOCK_COST: f32 = 15.0;
const STAMINA_PER_S: f32 = 35.0;
const STAMINA_WAIT_S: f32 = 0.5;
/// O pesado dura mais que o leve da mesma espada.
const HEAVY_TIME: f32 = 1.6;
/// Quanto o jogador avança durante a preparação de um golpe, para acompanhar o empurrão no alvo.
const ATTACK_ADVANCE: f32 = 4.5;
/// Quanto o golpe pesado da rapieira atravessa.
const RAPIER_CHARGE: f32 = 56.0;
/// E o da lança, que já alcança longe.
const LANCE_CHARGE: f32 = 22.0;
/// Depois de aparar ou contra-atacar no vazio, a guarda baixa por um instante.
const GUARD_REST_S: f32 = 0.2;
const TRANSITION_S: f32 = 0.4;
/// Tempo para trocar de espada depois de um acerto e soltar o golpe de transição.
const TRANSITION_WINDOW_S: f32 = 0.35;
const TRANSITION_WAIT_S: f32 = 1.5;
/// Até onde a transição da rapieira busca um alvo, e a que distância para dele.
const LUNGE_SEEK: f32 = 96.0;
const LUNGE_STOP: f32 = 16.0;
pub(crate) const GLINT_FROM_S: f32 = 0.5;
pub(crate) const GLINT_TO_S: f32 = 0.65;
/// Segurar o corte carregado além disso solta o golpe.
const CHARGE_MAX_S: f32 = 1.0;
/// A carga da Quebra-Muro passa por três níveis antes de sair sozinha.
const WALL_CHARGE_MAX_S: f32 = 1.5;
/// Quantos Passos Cortantes cabem em um uso.
const LINKS: u8 = 3;
const LAST_LINK_BONUS: f32 = 1.5;
const HURT_S: f32 = 0.25;
const HURT_SAFE_S: f32 = 0.75;
const HURT_PUSH: f32 = 12.0;
/// Até onde vão, somados, a redução de dano recebido e o desconto da esquiva.
pub const MAX_SHIELD: f32 = 0.5;
pub const MAX_LIGHT: f32 = 0.6;

/// Metade do corpo do jogador que bate nas paredes.
pub const PLAYER_HALF: Vec2 = vec2(5.0, 4.0);
/// Raio do corpo que recebe golpes.
pub const PLAYER_RADIUS: f32 = 5.0;

/// O que o jogador está fazendo. `t` conta os passos já feitos da ação.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Free,
    Dodge {
        t: u32,
        dir: Vec2,
    },
    /// Segurando o golpe pesado da katana ou da Quebra-Muro.
    Charge {
        t: u32,
        /// Golpes leves dados antes, que mudam o que sai em um toque.
        lights: u8,
    },
    Attack(AttackState),
    Guard {
        t: u32,
    },
    /// A Roseira: todo golpe recebido vira contra-ataque.
    Thorns {
        t: u32,
        cast: Cast,
    },
    Drink {
        t: u32,
        kind: FlaskKind,
    },
    Hurt {
        t: u32,
    },
    Dead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Windup,
    Active,
    Recovery,
}

/// O golpe que está saindo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Posição no combo, de 1 a 3.
    Light(u8),
    Heavy,
    /// Pesado no meio de um combo.
    Branch(Branch),
    /// Golpe final em quem está com a postura quebrada.
    Finisher,
    /// Resposta da katana a um golpe defendido.
    Counter,
    /// Golpe da espada que entra em uma troca.
    Transition,
    Skill(SkillId),
}

/// O botão e a força ficam decididos no uso, inclusive para as emendas e os espinhos.
#[derive(Clone, Debug, PartialEq)]
pub struct Cast {
    pub(crate) mods: crate::modifier::Modifiers,
    pub slot: usize,
    pub power: f32,
    /// O que a regra da classe multiplica neste golpe, decidido quando ele começa.
    pub(crate) boost: f32,
    /// Se este golpe consumiu o golpe preparado do Assassino.
    pub(crate) prepared: bool,
    /// O vestido e a arma do começo da skill, para as emendas e os espinhos dela.
    pub(crate) worn: Option<Arc<Outfit>>,
    /// De onde saem os sorteios das chances de efeito deste uso. Zero não sorteia.
    pub(crate) seed: u64,
    /// Categorias (`Tag`) da skill no momento em que o uso começou.
    pub(crate) tags: u16,
}

impl Default for Cast {
    fn default() -> Self {
        Cast {
            mods: Default::default(),
            slot: 0,
            power: 0.0,
            boost: 1.0,
            prepared: false,
            worn: None,
            seed: 0,
            tags: 0,
        }
    }
}

impl Cast {
    pub fn form(&self) -> Option<ModId> {
        self.mods.form()
    }

    pub fn effect(&self) -> Option<ModId> {
        self.mods.effect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttackState {
    pub mv: Move,
    pub sword: SwordId,
    pub kind: SwordKind,
    pub crit: bool,
    pub t: u32,
    pub total: u32,
    /// Quem este golpe já acertou.
    pub hit: Vec<EntityId>,
    /// O único que uma finalização acerta.
    pub target: Option<EntityId>,
    /// O que a espada pôs a mais neste golpe pesado.
    pub gift: Gift,
    /// Qual dos passos seguidos do Passo Cortante é este, de 1 a 3.
    pub link: u8,
    pub cast: Cast,
    /// Se a técnica foi apertada de novo para emendar.
    chained: bool,
    /// Quem a Investida já esmagou contra a parede.
    pub(crate) smashed: Vec<EntityId>,
    /// Bônus dos impactos do Cavaleiro gastos neste golpe.
    pub(crate) impact_bonus: f32,
    /// Para onde o jogador apontava ao começar, para os disparos.
    pub(crate) aim: Vec2,
    /// Trocar de roupa ou de arma não muda o golpe já iniciado.
    /// Atrás de um ponteiro, para a soma dos status não engordar toda `Action`.
    pub(crate) outfit: Option<Arc<Outfit>>,
    /// Com a Velocidade de ataque: a duração sem ela e quantos cortes têm de caber no golpe. Zero nos
    /// golpes que ela não encurta.
    unhasted: u32,
    cuts_to_fit: u32,
    /// O número deste ataque, para o Bastião valer em um só.
    pub(crate) stamp: Option<u32>,
    /// Quanto a Troca Afiada multiplica este golpe, decidido quando ele começa.
    pub(crate) swap_power: f32,
    /// Se o Eco já contou este golpe, e se o repete.
    pub(crate) echoing: Option<bool>,
    /// Se o Ki estava cheio quando o ataque começou (Punho Cheio e Onda).
    pub(crate) full_ki: bool,
    /// Se o jogador estava parado há 1 s quando o ataque começou (Alvo Parado).
    pub(crate) still: bool,
    /// Sorteio de crítico do começo do golpe, para Ponta Dura.
    pub(crate) crit_roll: f32,
    /// Quanto o jogador anda na preparação e no corte.
    pub(crate) advance: [Vec2; 2],
    /// Cortes de um golpe das adagas, se ele atira uma delas e se já acertou.
    pub cuts: u8,
    pub throws: bool,
    pub(crate) landed: bool,
    /// Se o fio da esquiva perfeita vale também para os cortes seguintes.
    pub(crate) sharp: bool,
    /// Para onde quem golpeia olha quando termina.
    pub(crate) turns: Option<Vec2>,
    queued: Option<Queued>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Queued {
    Light,
    Heavy,
}

impl AttackState {
    fn new(mv: Move, sword: &SwordDef, dir: Vec2) -> Self {
        let total = match mv {
            Move::Light(_) | Move::Counter => ticks(sword.light_s),
            Move::Heavy => ticks(sword.light_s * HEAVY_TIME),
            Move::Branch(branch) => ticks(sword.light_s * branch.time()),
            Move::Finisher => ticks(finish::TIME_S),
            Move::Transition => ticks(TRANSITION_S),
            Move::Skill(id) => id.total(),
        };
        let advance = match (mv, sword.kind) {
            // Quem atira fica onde está.
            (Move::Light(_) | Move::Heavy | Move::Transition, kind) if kind.shoots() => {
                [Vec2::ZERO; 2]
            }
            (Move::Heavy, SwordKind::Rapier) => [Vec2::ZERO, dir * RAPIER_CHARGE],
            (Move::Heavy, SwordKind::Lance) => [Vec2::ZERO, dir * LANCE_CHARGE],
            (Move::Skill(id), _) => [dir * id.leap(), dir * id.dash()],
            (Move::Branch(branch), _) => branch.advance(dir),
            _ => [dir * ATTACK_ADVANCE, Vec2::ZERO],
        };
        AttackState {
            mv,
            sword: sword.id,
            kind: sword.kind,
            crit: mv == Move::Transition && sword.kind == SwordKind::Katana,
            t: 0,
            total,
            hit: Vec::new(),
            target: None,
            gift: Gift::None,
            link: 1,
            cast: Cast::default(),
            chained: false,
            smashed: Vec::new(),
            impact_bonus: 1.0,
            aim: dir,
            outfit: None,
            unhasted: 0,
            cuts_to_fit: 0,
            stamp: None,
            swap_power: 1.0,
            echoing: None,
            full_ki: false,
            still: false,
            crit_roll: 1.0,
            advance,
            cuts: 1,
            throws: false,
            landed: false,
            sharp: false,
            turns: None,
            queued: None,
        }
    }

    /// O primeiro golpe leve do combo, para medir o dano de um efeito.
    pub(crate) fn light(sword: &SwordDef) -> Self {
        AttackState::new(Move::Light(1), sword, Vec2::ZERO)
    }

    /// Um espinho da Roseira.
    pub(crate) fn thorn(sword: &SwordDef) -> Self {
        AttackState::new(Move::Skill(SkillId::Roseira), sword, Vec2::ZERO)
    }

    /// Se é um golpe forte: pesado, do meio do combo ou final.
    pub fn heavy(&self) -> bool {
        matches!(self.mv, Move::Heavy | Move::Branch(_) | Move::Finisher)
    }

    /// Se neste passo uma nova estocada começa e pode acertar os mesmos alvos.
    fn repeats(&self) -> bool {
        if self.unhasted > 0 {
            return self.quick_repeats();
        }
        if self.cuts_again() {
            return true;
        }
        match self.mv {
            Move::Skill(id) => id.repeats(self.t),
            Move::Branch(branch) => {
                self.phase() == Phase::Active && branch.repeats(self.t - self.marks().0 - 1)
            }
            _ => false,
        }
    }

    /// Passos feitos quando a preparação e o corte terminam: 30% e 60% do golpe.
    pub(crate) fn marks(&self) -> (u32, u32) {
        if let Move::Skill(id) = self.mv {
            return id.marks();
        }
        let windup = (self.total as f32 * 0.3) as u32;
        let active = (self.total as f32 * 0.6) as u32;
        // Um golpe encurtado pela Velocidade ainda tem um passo para cada corte.
        let fit = match self.unhasted {
            0 => 0,
            _ => self.cuts_to_fit.max(u32::from(self.cuts)),
        };
        (windup, active.max(windup + fit))
    }

    /// Os cortes de um golpe encurtado pela Velocidade: os mesmos do golpe inteiro, apertados no
    /// corte mais curto, cada um no seu passo.
    fn quick_repeats(&self) -> bool {
        if self.phase() != Phase::Active {
            return false;
        }
        let mut whole = self.clone();
        (whole.total, whole.unhasted, whole.cuts_to_fit) = (self.unhasted, 0, 0);
        let (first, last) = whole.marks();
        let (windup, active) = self.marks();
        let (long, short) = ((last - first).max(1), active - windup);
        let since = self.t - windup - 1;
        let cuts = whole.strikes();
        let many = cuts.len() as u32;
        let mut at = 0;
        cuts.iter().zip(0..).skip(1).any(|(cut, n)| {
            let fit = (cut - first - 1) * short / long;
            // Nunca dois no mesmo passo, nem além do fim do corte.
            at = fit.max(at + 1).min(short.saturating_sub(many - n));
            at == since
        })
    }

    /// 30% de preparação, 30% cortando e 40% de recuperação.
    pub fn phase(&self) -> Phase {
        let (windup, active) = self.marks();
        if self.t <= windup {
            Phase::Windup
        } else if self.t <= active {
            Phase::Active
        } else {
            Phase::Recovery
        }
    }

    /// Andamento do corte: negativo na preparação, de 0 a 1 enquanto corta e acima de 1 depois.
    pub fn cut(&self) -> f32 {
        let (windup, active) = self.marks();
        (self.t as f32 - windup as f32) / (active - windup).max(1) as f32
    }

    /// Para a tela: o que este golpe alcança de perto, igual ao que a regra usa para acertar.
    pub fn area(&self, sword: &SwordDef) -> Option<Shape> {
        self.shape(sword)
    }

    /// Para a tela: os passos em que a preparação e o corte terminam.
    pub fn steps(&self) -> (u32, u32) {
        self.marks()
    }

    /// Para a tela: os passos em que começa cada corte ou volta que pode acertar de novo.
    pub fn strikes(&self) -> Vec<u32> {
        let (windup, active) = self.marks();
        let first = windup + 1;
        let mut at = self.clone();
        let again = (first + 1..=active).filter(|&t| {
            at.t = t;
            at.repeats()
        });
        std::iter::once(first).chain(again).collect()
    }

    /// Quanto o jogador anda neste passo do golpe.
    fn movement(&self) -> Vec2 {
        let (windup, active) = self.marks();
        match self.phase() {
            Phase::Windup => self.advance[0] * (1.0 / windup.max(1) as f32),
            Phase::Active => self.advance[1] * (1.0 / (active - windup).max(1) as f32),
            Phase::Recovery => Vec2::ZERO,
        }
    }

    /// Multiplicador de dano do golpe.
    pub(crate) fn power(&self) -> f32 {
        self.share() * self.move_power()
    }

    fn move_power(&self) -> f32 {
        match self.mv {
            Move::Light(3) | Move::Counter => 1.5,
            Move::Light(_) => 1.0,
            Move::Heavy => self.gift.power(),
            Move::Branch(branch) => branch.power(),
            Move::Finisher => finish::power(self.sword),
            Move::Transition => 1.2,
            Move::Skill(SkillId::PassoCortante) if self.link == LINKS => {
                self.cast.power * LAST_LINK_BONUS
            }
            Move::Skill(_) => self.cast.power,
        }
    }

    /// Quanto o golpe empurra, em pixels.
    pub(crate) fn push(&self) -> f32 {
        if let Some(push) = self.family_push() {
            return push;
        }
        match self.mv {
            Move::Heavy if matches!(self.gift, Gift::Oath(_)) => 30.0,
            Move::Heavy | Move::Finisher => 14.0,
            Move::Branch(branch) => branch.push(),
            Move::Skill(id) => id.push(),
            _ => 4.0,
        }
    }

    /// Se este passo cortante ainda pode emendar outro.
    pub(crate) fn links(&self) -> bool {
        self.mv == Move::Skill(SkillId::PassoCortante) && self.link < LINKS && !self.hit.is_empty()
    }

    /// Se o golpe leva o jogador por cima do que estiver no caminho.
    pub(crate) fn dashes(&self) -> bool {
        if self.mv == Move::Branch(Branch::PoleVault) && self.phase() == Phase::Windup {
            return true;
        }
        (self.phase() == Phase::Active && self.advance[1] != Vec2::ZERO)
            || (self.mv == Move::Skill(SkillId::Machadada) && self.phase() == Phase::Windup)
    }

    /// Verdadeiro no primeiro passo do corte.
    pub(crate) fn just_opened(&self) -> bool {
        self.t == self.marks().0 + 1
    }

    pub(crate) fn posture(&self, sword: &SwordDef) -> PostureHit {
        if let Some(points) = self.family_posture(sword) {
            return PostureHit::Points(points);
        }
        match self.mv {
            Move::Heavy => PostureHit::Points(
                sword.posture
                    * match self.gift {
                        Gift::Charge(level) => 1.0 + f32::from(level),
                        Gift::Draw(power) => power.min(2.0),
                        _ => 2.0,
                    },
            ),
            Move::Branch(branch) => PostureHit::Points(sword.posture * branch.posture()),
            Move::Counter => PostureHit::Points(sword.posture * 2.0),
            Move::Skill(id) => id.posture(sword),
            Move::Transition if self.kind == SwordKind::Greatsword => PostureHit::Break,
            Move::Transition if self.kind == SwordKind::Lance => {
                PostureHit::Points(sword.posture * 2.0)
            }
            _ => PostureHit::Points(sword.posture),
        }
    }

    /// Se este golpe é uma estocada, e não um corte.
    pub fn stabs(&self) -> bool {
        match (self.mv, self.kind) {
            (Move::Skill(_) | Move::Finisher | Move::Counter, _) => false,
            (Move::Branch(branch), _) => {
                matches!(branch, Branch::Triple | Branch::Skewer | Branch::Retreat)
            }
            (_, SwordKind::Rapier) => true,
            (mv, SwordKind::Lance) => !matches!(mv, Move::Light(3) | Move::Transition),
            _ => false,
        }
    }

    /// Quanto a Área multiplica o alcance da skill.
    pub fn grow(&self) -> f32 {
        let area = |worn: &Arc<Outfit>| worn.bonus.sheet.get(AffixKind::Area);
        1.0 + self.outfit.as_ref().map_or(0.0, area)
    }

    /// O que o golpe alcança, ou `None` se ele não corta de perto.
    pub(crate) fn shape(&self, sword: &SwordDef) -> Option<Shape> {
        let reach = sword.reach;
        match self.gift {
            Gift::FullMoon => {
                return Some(Shape::Arc {
                    reach: reach + 14.0,
                    cos: -1.1,
                });
            }
            Gift::Charge(3) => {
                return Some(Shape::Arc {
                    reach: reach + 14.0,
                    cos: 0.0,
                });
            }
            Gift::Oath(_) => {
                return Some(Shape::Arc {
                    reach: reach + 12.0,
                    cos: 0.5,
                });
            }
            Gift::None
            | Gift::Charge(_)
            | Gift::Blood
            | Gift::Draw(_)
            | Gift::Glint
            | Gift::Candles => {}
        }
        if let (Move::Light(_) | Move::Heavy | Move::Transition, Some(shape)) =
            (self.mv, self.family_shape(reach))
        {
            // A adaga atirada sai em `unleash`.
            return (!self.throws).then_some(shape);
        }
        Some(match (self.mv, self.kind) {
            (Move::Skill(id), _) => return id.shape().map(|shape| shape.grown(self.grow())),
            // O disparo sai em `unleash`. O chute, a onda e o golpe final chegam perto.
            _ if self.shoots() => return None,
            (Move::Branch(branch), _) => branch.shape(reach),
            (Move::Finisher, _) => Shape::Arc {
                reach: finish::REACH,
                cos: 0.5,
            },
            (Move::Counter, _) => Shape::Arc {
                reach: reach + 8.0,
                cos: 0.2,
            },
            (_, SwordKind::Katana) => Shape::Arc { reach, cos: 0.5 },
            (Move::Heavy, SwordKind::Greatsword) => Shape::Arc {
                reach: reach + 4.0,
                cos: 0.7,
            },
            (_, SwordKind::Greatsword) => Shape::Arc { reach, cos: 0.2 },
            (Move::Heavy, SwordKind::Rapier) => Shape::Thrust { reach: 20.0 },
            (_, SwordKind::Rapier) => Shape::Thrust { reach },
            // O terceiro golpe da lança e a troca varrem em volta.
            (Move::Light(3) | Move::Transition, SwordKind::Lance) => Shape::Arc {
                reach: reach - 6.0,
                cos: 0.0,
            },
            (Move::Heavy, SwordKind::Lance) => Shape::Thrust { reach: reach + 6.0 },
            (_, SwordKind::Lance) => Shape::Thrust { reach },
            // Não chega aqui: os golpes das outras famílias já saíram acima.
            (_, _) => Shape::Arc { reach, cos: 0.5 },
        })
    }
}

/// A Velocidade de ataque encurta leves, pesados, combos, golpe final, troca e o preparo do arco, e
/// não as skills nem o contra-ataque. Nenhum corte se perde.
fn quicken(attack: &mut AttackState) {
    let haste = |worn: &Arc<Outfit>| worn.bonus.sheet.get(AffixKind::Haste);
    let haste = attack.outfit.as_ref().map_or(0.0, haste);
    let speed = (1.0 + haste) * crate::deeds_b::quicken_mult(attack);
    if speed <= 1.0 || matches!(attack.mv, Move::Skill(_) | Move::Counter) {
        return;
    }
    let cuts = attack.strikes().len() as u32;
    attack.unhasted = attack.total;
    attack.cuts_to_fit = cuts;
    attack.total = ((attack.total as f32 / speed).round() as u32).max(cuts + 2);
}

/// O que a defesa fez com um golpe recebido de frente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuardResult {
    None,
    Blocked { taken: f32 },
    Parried,
    Countered,
}

/// Aplica a defesa da espada a um golpe de `incoming` de dano.
pub fn resolve_guard(player: &mut Player, sword: &SwordDef, incoming: f32) -> GuardResult {
    if !player.can_guard() {
        return GuardResult::None;
    }
    let Action::Guard { t } = player.action else {
        return GuardResult::None;
    };
    let in_time = t <= ticks(sword.guard_s);
    match sword.kind {
        kind if kind.holds_guard() && (player.spend(player.block_cost()) || player.last_breath()) => {
            GuardResult::Blocked {
                taken: incoming * (1.0 - sword.block),
            }
        }
        // O arco não apara: a defesa dele é a pancada, que não segura dano.
        SwordKind::Rapier | SwordKind::Daggers | SwordKind::Fists if in_time => GuardResult::Parried,
        SwordKind::Katana if in_time => GuardResult::Countered,
        _ => GuardResult::None,
    }
}

/// Botões seguráveis que desceram neste passo.
#[derive(Clone, Copy)]
struct Pressed {
    heavy: bool,
    guard: bool,
}

/// Quem está em volta do jogador.
#[derive(Clone, Copy)]
pub(crate) struct Around {
    pub nearest: Option<Vec2>,
    /// O mais próximo com a postura quebrada, ao alcance de uma finalização.
    pub broken: Option<(EntityId, Vec2)>,
}

/// Se soltar o corte carregado agora causa crítico.
pub fn on_glint(t: u32) -> bool {
    (ticks(GLINT_FROM_S)..=ticks(GLINT_TO_S)).contains(&t)
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec2,
    pub facing: Dir8,
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    /// A mana das skills e a reserva da classe.
    pub mana: f32,
    pub max_mana: f32,
    /// Mana base da classe, guardada para recompor o máximo depois de Magia de Sangue.
    pub(crate) base_mana: f32,
    /// Mana máxima que as peças e a arma na mão somam agora.
    pub(crate) mana_bonus: f32,
    pub flasks: [Flask; 2],
    pub(crate) sips: [Sip; 2],
    /// O escudo de energia e o quanto ele guarda.
    pub ward: f32,
    pub max_ward: f32,
    pub(crate) warding: Warding,
    pub action: Action,
    pub class: ClassId,
    /// As duas espadas em uso e qual está na mão.
    pub equipped: [Option<SwordId>; 2],
    pub active: usize,
    pub level: u32,
    pub xp: u32,
    /// Pontos para gastar.
    pub points: u32,
    /// As casas da árvore pegas com pontos, em ordem de número.
    pub(crate) tree: Vec<NodeId>,
    /// A ascendência escolhida, os pontos dela por gastar e quantas casas há em cada ramo.
    pub ascent: Option<Ascent>,
    pub ascent_points: u32,
    pub(crate) branches: [u8; BRANCHES],
    /// Acertos seguidos do Ronin.
    pub streak: u8,
    /// Impactos guardados pelo Cavaleiro.
    pub impacts: u8,
    /// O que as espadas guardam durante a luta.
    pub soul: Soul,
    /// E o que os efeitos das peças guardam.
    pub relic: RelicState,
    /// E o que a regra da classe guarda.
    pub rule: Rule,
    /// E o que os pilares da árvore guardam.
    pub pillars: PillarState,
    pub(crate) deeds_a: crate::deeds_a::DeedsA,
    /// E o que as notáveis das classes guardam durante a luta.
    pub(crate) deeds_b: DeedsBState,
    /// E o que os do anel e do amuleto guardam.
    pub charmed: CharmedState,
    pub owned: Vec<SwordId>,
    pub loadout: Loadout,
    pub(crate) memories: [SwordProgress; SwordId::ALL.len()],
    pub workshop: crate::workshop::Workshop,
    pub orbs: crate::orb::Pouch,
    /// Cada peça guardada.
    pub(crate) gear: Vec<Gear>,
    /// A peça em uso de cada arma. O jogo lembra mesmo quando ela sai das mãos.
    pub(crate) in_use: [Option<GearId>; SwordId::ALL.len()],
    pub(crate) next_gear: GearId,
    /// Os sorteios dos status, separados dos do mundo.
    pub(crate) dice: Rng,
    pub(crate) worn: [Option<GearId>; 6],
    /// O que as peças vestidas e os bônus dos chefes somam.
    pub bonus: Bonus,
    /// O que escolheu de cada chefe vencido.
    pub boons: Vec<Boon>,
    /// Passos desde o último acerto.
    pub since_hit: u32,
    /// Passos que faltam para o golpe afiado de uma esquiva perfeita perder o fio.
    pub focus: u32,
    /// Se a esquiva atual já foi perfeita.
    rewarded: bool,
    /// Verdadeiro se o jogador andou no último passo.
    pub walking: bool,
    stamina_wait: u32,
    /// Passos de proteção que faltam depois de levar dano.
    pub(crate) safe: u32,
    push: Push,
    heavy_was_down: bool,
    guard_was_down: bool,
    /// Para onde o direcional aponta neste passo, sem arredondar para as oito direções.
    pointing: Vec2,
    transition_wait: u32,
    /// Aparou neste passo, e o conjunto da Forja ainda não respondeu.
    pub(crate) sparked: bool,
    /// O medidor de veneno, de 0 a 1, e se ele já encheu e está agindo.
    pub venom: f32,
    pub sick: bool,
}

impl Player {
    pub fn new(pos: Vec2, class: ClassId, max_hp: f32, sword: Option<SwordId>) -> Self {
        Player {
            pos,
            facing: Dir8::Down,
            hp: max_hp,
            max_hp,
            stamina: 100.0,
            max_stamina: 100.0,
            // Quem cria o mundo põe a reserva da classe.
            mana: 0.0,
            max_mana: 0.0,
            base_mana: 0.0,
            mana_bonus: 0.0,
            flasks: [Flask::full(); 2],
            sips: Default::default(),
            ward: 0.0,
            max_ward: 0.0,
            warding: Warding::default(),
            action: Action::Free,
            class,
            equipped: [sword, None],
            active: 0,
            level: 1,
            xp: 0,
            points: 0,
            tree: Vec::new(),
            ascent: None,
            ascent_points: 0,
            branches: [0; BRANCHES],
            streak: 0,
            impacts: 0,
            soul: Soul::default(),
            relic: RelicState::default(),
            rule: Rule::default(),
            pillars: PillarState::default(),
            deeds_a: Default::default(),
            deeds_b: DeedsBState::default(),
            charmed: CharmedState::default(),
            owned: sword.into_iter().collect(),
            loadout: Loadout::default(),
            memories: Default::default(),
            workshop: Default::default(),
            orbs: Default::default(),
            gear: Vec::new(),
            in_use: [None; SwordId::ALL.len()],
            next_gear: 0,
            dice: Rng::new(0),
            worn: [None; 6],
            bonus: Bonus::default(),
            boons: Vec::new(),
            since_hit: u32::MAX,
            focus: 0,
            rewarded: false,
            walking: false,
            stamina_wait: 0,
            safe: 0,
            push: Push::default(),
            heavy_was_down: false,
            guard_was_down: false,
            pointing: Vec2::ZERO,
            transition_wait: 0,
            sparked: false,
            venom: 0.0,
            sick: false,
        }
    }

    /// A espada na mão.
    pub fn sword(&self) -> Option<SwordId> {
        self.equipped[self.active]
    }

    /// Põe uma espada em um espaço, cancelando o que estiver fazendo. Se ela já está no outro
    /// espaço, as duas trocam de lugar. Devolve `false` se o jogador não a tem.
    pub fn equip(&mut self, slot: usize, id: SwordId) -> bool {
        if !self.owned.contains(&id) {
            return false;
        }
        let before = self.held_gear();
        let other = 1 - slot;
        if self.equipped[other] == Some(id) {
            self.equipped.swap(0, 1);
        } else {
            self.equipped[slot] = Some(id);
        }
        if self.equipped[self.active].is_none() {
            self.active = 1 - self.active;
        }
        if self.alive() {
            self.action = Action::Free;
        }
        self.soul.thrown = false;
        self.relic_follows(before);
        self.refresh_pools();
        true
    }

    /// Guarda uma espada nova e a equipa se houver espaço.
    pub(crate) fn take_in_hand(&mut self, id: SwordId) {
        self.owned.push(id);
        if let Some(slot) = [self.active, 1 - self.active]
            .into_iter()
            .find(|&slot| self.equipped[slot].is_none())
        {
            self.equipped[slot] = Some(id);
            self.refresh_pools();
        }
    }

    /// Refaz a mana e o escudo máximos quando muda a arma na mão. Nunca enche nada.
    pub(crate) fn refresh_pools(&mut self) {
        self.retrade();
        self.remana();
    }

    /// Descansa em uma fogueira.
    pub(crate) fn rest(&mut self) {
        self.hp = self.max_hp;
        self.fill_ward();
        self.stamina = self.max_stamina;
        self.fill_mana();
        self.refill_flasks();
        self.streak = 0;
        self.impacts = 0;
        self.deeds_a = Default::default();
        self.focus = 0;
        self.clean_venom();
        self.soul = Soul::default();
        self.end_relic();
        self.charmed = CharmedState::default();
        self.rule = Rule::default();
        self.pillars = PillarState::default();
        self.deeds_b = DeedsBState::default();
    }

    /// Acorda ao lado de uma fogueira, depois de cair.
    pub(crate) fn revive(&mut self, at: Vec2) {
        self.rest();
        self.pos = at;
        self.facing = Dir8::Down;
        self.action = Action::Free;
        self.push = Push::default();
        self.safe = 0;
    }

    /// Aparece do outro lado de uma porta, olhando para dentro.
    pub(crate) fn arrive(&mut self, at: Vec2, way: Vec2) {
        self.pos = at;
        self.face(way);
        self.action = Action::Free;
        self.push = Push::default();
        self.soul.thrown = false;
    }

    pub fn alive(&self) -> bool {
        self.action != Action::Dead
    }

    pub fn invulnerable(&self) -> bool {
        let dodging = matches!(self.action, Action::Dodge { t, .. } if t <= ticks(DODGE_SAFE_S));
        let shielded = matches!(&self.action, Action::Attack(a)
        if a.phase() != Phase::Recovery
            && match a.mv {
                Move::Skill(SkillId::PassoSombrio) => a.phase() == Phase::Windup,
                Move::Skill(id) => id.protects(),
                mv => mv == Move::Finisher,
            });
        dodging || shielded || self.recently_hurt() || !self.alive()
    }

    /// Se a esquiva acabou de começar e um golpe agora a tornaria perfeita.
    pub(crate) fn fresh_dodge(&self) -> bool {
        matches!(self.action, Action::Dodge { t, .. } if t <= DODGE_PERFECT)
    }

    /// Recompensa uma esquiva no último instante: devolve o fôlego e afia o próximo golpe.
    /// Devolve `false` se esta esquiva já foi recompensada.
    pub(crate) fn dodge_perfectly(&mut self) -> bool {
        if self.rewarded {
            return false;
        }
        self.rewarded = true;
        self.stamina = (self.stamina + self.dodge_cost()).min(self.max_stamina);
        self.focus = ticks(FOCUS_S);
        self.pillar_perfect_dodge();
        self.deeds_b_perfect_dodge();
        true
    }

    /// Se o pesado resiste a um golpe recebido.
    pub fn unstoppable(&self) -> bool {
        self.unshakable() || self.sword() == Some(SwordId::QuebraMuro)
            && match &self.action {
                Action::Charge { .. } => true,
                Action::Attack(a) => a.heavy() && a.phase() != Phase::Recovery,
                _ => false,
            }
    }

    /// Protegido por ter acabado de levar dano.
    pub fn recently_hurt(&self) -> bool {
        self.safe > 0
    }

    /// Avança um passo.
    pub(crate) fn step(
        &mut self,
        input: &Input,
        data: &GameData,
        map: &Map,
        around: Around,
        events: &mut Vec<Event>,
    ) {
        let pressed = Pressed {
            heavy: input.heavy && !self.heavy_was_down,
            guard: input.guard && !self.guard_was_down,
        };
        self.heavy_was_down = input.heavy;
        self.guard_was_down = input.guard;
        self.walking = false;
        if !self.alive() {
            return;
        }
        self.recover_stamina();
        self.recover_mana();
        self.tick_sips();
        self.ward_flows(events);
        self.soul.step();
        self.safe = self.safe.saturating_sub(1);
        self.since_hit = self.since_hit.saturating_add(1);
        self.focus = self.focus.saturating_sub(1);
        self.wear_relic();
        self.wear_charms();
        self.rule_step();
        self.tick_deeds_a();
        self.transition_wait = self.transition_wait.saturating_sub(1);
        let pushed = self.push.advance();
        self.pos = map.slide(self.pos, PLAYER_HALF, pushed);

        let stick = if input.mv.length() > 1.0 {
            input.mv.normalized()
        } else {
            input.mv
        };
        self.pointing = stick.normalized();
        if input.swap {
            self.swap(data, around.nearest, events);
        }
        let sword = self.sword().map(|id| data.sword(id));
        self.start_action(input, pressed, stick, (sword, around), data, events);
        self.advance_action(input, pressed, stick, sword, (map, around), events);
        self.deeds_b_step();
    }

    /// Troca de espada. Logo depois de um acerto, a que entra já sai golpeando.
    fn swap(&mut self, data: &GameData, nearest: Option<Vec2>, events: &mut Vec<Event>) {
        let other = 1 - self.active;
        let Some(incoming) = self.equipped[other] else {
            return;
        };
        let busy = match &self.action {
            Action::Attack(a) => a.phase() == Phase::Windup,
            Action::Charge { .. }
            | Action::Thorns { .. }
            | Action::Drink { .. }
            | Action::Hurt { .. }
            | Action::Dead => true,
            Action::Free | Action::Guard { .. } | Action::Dodge { .. } => false,
        };
        if busy {
            return;
        }
        self.active = other;
        self.swap_deeds_a();
        self.soul.thrown = false;
        self.end_relic();
        self.refresh_pools();
        if matches!(self.action, Action::Dodge { .. }) {
            return;
        }
        self.action = Action::Free;
        if self.transition_wait > 0 || self.since_hit > ticks(TRANSITION_WINDOW_S) {
            return;
        }
        let sword = data.sword(incoming);
        let to_target = nearest
            .map(|n| n - self.pos)
            .filter(|d| d.length() <= LUNGE_SEEK);
        let mut attack = AttackState::new(Move::Transition, sword, self.facing.vec());
        let lunges = matches!(
            sword.kind,
            SwordKind::Rapier | SwordKind::Daggers | SwordKind::Fists
        );
        if let (true, Some(to)) = (lunges, to_target) {
            self.face(to);
            attack.advance[0] = to.normalized() * (to.length() - LUNGE_STOP).max(0.0);
        }
        self.transition_wait = ticks(TRANSITION_WAIT_S);
        self.begin(attack);
        if self.swap_power() > 1.0 {
            events.push(Event::Relic {
                effect: Effect::SharpSwap,
                pos: self.pos,
            });
        }
        events.push(Event::Transition { kind: sword.kind });
    }

    /// Começa uma ação nova, se a atual permitir.
    fn start_action(
        &mut self,
        input: &Input,
        pressed: Pressed,
        stick: Vec2,
        (sword, around): (Option<&SwordDef>, Around),
        data: &GameData,
        events: &mut Vec<Event>,
    ) {
        let free = matches!(self.action, Action::Free);
        let recovering = matches!(&self.action, Action::Attack(a) if a.phase() == Phase::Recovery);
        let guarding = matches!(self.action, Action::Guard { .. });

        if input.dodge
            && (free || recovering || guarding)
            && self.spend(self.dodge_cost())
        {
            self.face(stick);
            let dir = if stick == Vec2::ZERO {
                self.facing.vec()
            } else {
                stick.normalized()
            };
            self.action = Action::Dodge { t: 0, dir };
            self.rewarded = false;
            self.rule_dodge();
            self.hone(sword);
            events.push(Event::Dodged);
            return;
        }
        for kind in FlaskKind::ALL {
            if input.flasks[kind.index()] && self.try_drink(kind, events) {
                return;
            }
        }
        let Some(sword) = sword else { return };
        // O bloqueio do montante e o da lança valem enquanto segurado; as outras defesas, a cada toque.
        let holds = sword.kind.holds_guard();
        let linking =
            matches!(&self.action, Action::Attack(a) if a.links() && input.skills[a.cast.slot]);
        if linking {
            // A emenda é resolvida ao entrar na recuperação, sem gastar mais mana.
            return;
        }
        // Dois botões no mesmo passo: sai o primeiro que a mana paga.
        let slot = (0..self.open_slots()).find(|&i| input.skills[i] && self.can_cast(i, data));
        if (free || recovering)
            && let Some(slot) = slot
        {
            self.start_skill(slot, stick, sword, data, events);
        } else if pressed.heavy && (free || (recovering && around.broken.is_some())) {
            self.start_heavy(stick, sword, (0, around), events);
        } else if free && input.light {
            self.start_light(stick, sword, 1);
        } else if (free || recovering)
            && (pressed.guard || (holds && input.guard))
            && self.raise_guard(sword)
        {
            self.face(stick);
            self.action = Action::Guard { t: 0 };
        }
    }

    /// Com a Escama, a Leveza e os pilares. Nunca devolve fôlego.
    fn dodge_cost(&self) -> f32 {
        if self.deeds_b_dodge_free() {
            return 0.0;
        }
        DODGE_COST * (1.0 - self.stat(AffixKind::Light)) * self.pillar_dodge_cost()
    }

    fn start_light(&mut self, stick: Vec2, sword: &SwordDef, combo: u8) {
        self.face(stick);
        let mut attack = AttackState::new(Move::Light(combo), sword, self.facing.vec());
        attack.total = ticks(sword.light_s * self.soul.haste(sword.id));
        self.begin(attack);
    }

    fn start_skill(
        &mut self,
        slot: usize,
        stick: Vec2,
        sword: &SwordDef,
        data: &GameData,
        events: &mut Vec<Event>,
    ) {
        let Some(id) = self.loadout.slots[slot] else {
            return;
        };
        let def = data.skill(id);
        let ki_paid = self.pay_skill(def.cost, events);
        let worn = self.outfit_for(sword.id);
        let (boost, prepared) = self.rule_start(Strike::Skill, Some(id));
        let cast = Cast {
            slot,
            // A força vem da arma na mão, pelo dano por segundo dela.
            power: def.power * sword.skill_pace(),
            mods: crate::modifier::Modifiers::new(self.loadout.fits[slot]),
            boost: boost * crate::deeds_b::skill_boost(ki_paid, &worn),
            prepared,
            seed: self.seed_from(&worn),
            tags: crate::skill::Tag::mask(&def.tags),
            worn: Some(worn),
        };
        self.face(stick);
        if id == SkillId::Roseira {
            cast.mods.pay(self, events);
            self.action = Action::Thorns { t: 0, cast };
        } else {
            let mut attack = AttackState::new(Move::Skill(id), sword, self.facing.vec());
            attack.cast = cast;
            self.begin(attack);
        }
        if id == SkillId::PassoSombrio {
            events.push(Event::ShadowVanished { pos: self.pos });
        }
        events.push(Event::Skill(id));
    }

    /// Emenda outro passo cortante, para onde o jogador aponta ou para o inimigo mais próximo.
    fn next_link(
        &mut self,
        (link, cast): (u8, Cast),
        stick: Vec2,
        sword: &SwordDef,
        nearest: Option<Vec2>,
        events: &mut Vec<Event>,
    ) {
        let toward = nearest.map_or(Vec2::ZERO, |n| n - self.pos);
        self.face(if stick == Vec2::ZERO { toward } else { stick });
        let mv = Move::Skill(SkillId::PassoCortante);
        let mut attack = AttackState::new(mv, sword, self.facing.vec());
        attack.link = link;
        attack.cast = cast;
        self.begin(attack);
        events.push(Event::Skill(SkillId::PassoCortante));
    }

    /// O golpe que um toque no pesado solta depois de `lights` leves. A lua cheia e a promessa
    /// guardada têm prioridade.
    fn branch(&self, sword: &SwordDef, lights: u8) -> Option<Branch> {
        let saved = match sword.id {
            SwordId::VelaDeOsso => self.candles_full(),
            SwordId::LuaPartida => self.soul.moon == FULL_MOON,
            SwordId::Juramento => self.soul.oath > 0.0,
            _ => false,
        };
        Branch::of(sword.kind, lights).filter(|_| !saved)
    }

    /// Um golpe forte, que gasta os impactos do Cavaleiro mesmo se errar.
    fn strong_attack(&mut self, mv: Move, sword: &SwordDef) -> AttackState {
        let mut attack = AttackState::new(mv, sword, self.facing.vec());
        attack.impact_bonus = self.class_mult(true);
        self.impacts = 0;
        attack
    }

    fn strong_branch(
        &mut self,
        branch: Branch,
        sword: &SwordDef,
        nearest: Option<Vec2>,
    ) -> AttackState {
        let mut attack = self.strong_attack(Move::Branch(branch), sword);
        self.aim_branch(&mut attack, nearest);
        attack
    }

    /// Cria um golpe pesado, depois de `held` passos de carga. Ele gasta o que a espada guardou,
    /// mesmo se errar.
    fn heavy_attack(
        &mut self,
        sword: &SwordDef,
        held: u32,
        events: &mut Vec<Event>,
    ) -> AttackState {
        let mut attack = self.strong_attack(Move::Heavy, sword);
        attack.crit = sword.kind == SwordKind::Katana && on_glint(held);
        match sword.id {
            SwordId::QuebraMuro => attack.gift = Gift::Charge(charge_level(held)),
            SwordId::LuaPartida if self.soul.moon == FULL_MOON => {
                self.soul.moon = 0;
                attack.gift = Gift::FullMoon;
                attack.crit = true;
            }
            SwordId::Juramento if self.soul.oath > 0.0 => {
                attack.gift = Gift::Oath(std::mem::take(&mut self.soul.oath));
            }
            SwordId::UltimaGota if self.give_blood(events) => attack.gift = Gift::Blood,
            _ => {}
        }
        self.drawn(&mut attack, held);
        self.wound_up(&mut attack, held);
        attack
    }

    /// Avança até quem está com a postura quebrada e dá o golpe final.
    fn start_finisher(&mut self, sword: &SwordDef, (id, at): (EntityId, Vec2)) {
        let to = at - self.pos;
        self.face(to);
        let mut attack = self.strong_attack(Move::Finisher, sword);
        attack.target = Some(id);
        attack.advance = finish::advance(sword.id, to);
        self.begin(attack);
    }

    /// O golpe pesado, depois de `lights` golpes leves do combo.
    fn start_heavy(
        &mut self,
        stick: Vec2,
        sword: &SwordDef,
        (lights, around): (u8, Around),
        events: &mut Vec<Event>,
    ) {
        if let Some(target) = around.broken {
            self.start_finisher(sword, target);
            return;
        }
        if !self.spend(HEAVY_COST) {
            return;
        }
        self.face(stick);
        // Com as velas cheias, o orbe grande sai sem carregar.
        let holds = matches!(sword.kind, SwordKind::Katana | SwordKind::Fists)
            || sword.id == SwordId::QuebraMuro
            || (sword.kind.shoots() && !self.candles_full());
        if holds {
            self.action = Action::Charge { t: 0, lights };
            return;
        }
        let attack = match self.branch(sword, lights) {
            Some(branch) => self.strong_branch(branch, sword, around.nearest),
            None => self.heavy_attack(sword, 0, events),
        };
        self.begin(attack);
    }

    /// Velocidade de andar em pixels por segundo, com a arma na mão, o passo e os pilares.
    pub(crate) fn walk_speed(&self, sword: Option<SwordId>) -> f32 {
        WALK_SPEED
            * self.soul.stride(sword)
            * (1.0 + self.stat(AffixKind::Stride))
            * self.pillar_walk_speed()
            * self.deeds_b_walk_mult()
    }

    fn advance_action(
        &mut self,
        input: &Input,
        pressed: Pressed,
        stick: Vec2,
        sword: Option<&SwordDef>,
        (map, around): (&Map, Around),
        events: &mut Vec<Event>,
    ) {
        match &mut self.action {
            Action::Free => {
                if stick != Vec2::ZERO {
                    self.walking = true;
                    let speed = self.walk_speed(sword.map(|s| s.id)) / TICK_RATE;
                    self.pos = map.slide(self.pos, PLAYER_HALF, stick * speed);
                    self.face(stick);
                }
            }
            Action::Dodge { t, dir } => {
                let total = ticks(DODGE_S);
                self.pos = map.slide(
                    self.pos,
                    PLAYER_HALF,
                    *dir * (DODGE_DISTANCE / total as f32),
                );
                *t += 1;
                if *t >= total {
                    self.action = Action::Free;
                }
            }
            Action::Charge { t, lights } => {
                let levels = sword.is_some_and(|s| s.id == SwordId::QuebraMuro);
                let limit = if levels {
                    WALL_CHARGE_MAX_S
                } else {
                    CHARGE_MAX_S
                };
                if input.heavy && *t < ticks(limit) {
                    *t += 1;
                    if levels && charge_level(*t) > charge_level(*t - 1) {
                        events.push(Event::Charged(charge_level(*t)));
                    }
                    let held = *t;
                    self.face(stick);
                    if let Some(sword) = sword {
                        self.drawing(held, sword.kind, stick, map, events);
                    }
                } else if let Some(sword) = sword {
                    let (held, lights) = (*t, *lights);
                    let branch = self.branch(sword, lights).filter(|_| held <= TAP);
                    let attack = match branch {
                        Some(branch) => self.strong_branch(branch, sword, around.nearest),
                        None => self.heavy_attack(sword, held, events),
                    };
                    self.begin(attack);
                    // Depois de começar, que é quando a Velocidade decide a duração.
                    if let Action::Attack(attack) = &mut self.action {
                        attack.t = 1;
                        // A flecha e o orbe saem assim que se solta.
                        if attack.mv == Move::Heavy && attack.shoots() {
                            attack.t = attack.marks().0;
                        }
                    }
                }
            }
            Action::Attack(attack) => {
                attack.t += 1;
                if attack.repeats() {
                    attack.hit.clear();
                }
                self.pos = map.slide(self.pos, PLAYER_HALF, attack.movement());
                if attack.phase() != Phase::Windup {
                    attack.chained |= input.skills[attack.cast.slot];
                    if pressed.heavy {
                        attack.queued = Some(Queued::Heavy);
                    } else if input.light {
                        attack.queued = Some(Queued::Light);
                    }
                }
                if attack.chained && attack.links() && attack.phase() == Phase::Recovery {
                    let link = (attack.link + 1, attack.cast.clone());
                    if let Some(sword) = sword {
                        self.next_link(link, stick, sword, around.nearest, events);
                    }
                } else if attack.t >= attack.total {
                    let (queued, mv, turns) = (attack.queued, attack.mv, attack.turns);
                    if let Some(at) = turns {
                        self.face(at - self.pos);
                    }
                    self.action = Action::Free;
                    let combo = if let Move::Light(n) = mv {
                        n % 3 + 1
                    } else {
                        1
                    };
                    match (queued, sword) {
                        (Some(Queued::Light), Some(sword)) => self.start_light(stick, sword, combo),
                        (Some(Queued::Heavy), Some(sword)) => {
                            let lights = if let Move::Light(n) = mv { n } else { 0 };
                            self.start_heavy(stick, sword, (lights, around), events);
                        }
                        _ => {}
                    }
                }
            }
            Action::Guard { t } => {
                *t += 1;
                let over = match sword {
                    Some(s) if s.kind.holds_guard() => !input.guard,
                    Some(s) => *t > ticks(s.guard_s) + ticks(GUARD_REST_S),
                    None => true,
                };
                if over {
                    self.action = Action::Free;
                } else {
                    self.hold_barrier(sword);
                }
            }
            Action::Thorns { t, .. } => {
                *t += 1;
                if *t >= SkillId::Roseira.total() {
                    self.action = Action::Free;
                }
            }
            Action::Drink { t, kind } => {
                *t += 1;
                let (done, kind) = (*t >= DRINK_STEPS, *kind);
                if stick != Vec2::ZERO {
                    self.walking = true;
                    let speed = self.walk_speed(sword.map(|s| s.id)) * DRINK_SPEED / TICK_RATE;
                    self.pos = map.slide(self.pos, PLAYER_HALF, stick * speed);
                    self.face(stick);
                }
                if done {
                    self.finish_drink(kind, events);
                }
            }
            Action::Hurt { t } => {
                *t += 1;
                if *t >= ticks(HURT_S) {
                    self.action = Action::Free;
                }
            }
            Action::Dead => {}
        }
    }

    /// Conta um acerto, que gasta o fio da esquiva perfeita. `feed` é a mana e a vida por acerto: só
    /// vêm uma vez por ataque, e nunca de uma skill.
    pub(crate) fn landed_hit(&mut self, feed: Option<Feed>, events: &mut Vec<Event>) {
        self.since_hit = 0;
        self.focus = 0;
        if self.class == ClassId::Ronin {
            self.streak = (self.streak + 1).min(self.streak_limit());
        }
        if let Some(feed) = feed {
            self.mana_from_blow(feed.light_s, feed.mana);
            self.passing_cut(feed.transition);
            self.heal(self.max_hp * self.open_wound(feed.life) * feed.light_s, events);
        }
    }

    /// Começa o contra-ataque da katana. `struck` é quem já foi atingido por ele.
    pub(crate) fn counter(
        &mut self,
        sword: &SwordDef,
        dir: Vec2,
        struck: Option<EntityId>,
    ) -> AttackState {
        self.face(dir);
        self.riposte();
        let mut attack = AttackState::new(Move::Counter, sword, Vec2::ZERO);
        attack.t = attack.marks().0;
        attack.hit.extend(struck);
        (attack.cast.boost, attack.cast.prepared) = self.rule_start(Strike::Counter, None);
        attack.still = self.deeds_b_still_now();
        let attack = self.keen(attack);
        self.action = Action::Attack(attack.clone());
        attack
    }

    /// Um golpe começa.
    fn begin(&mut self, mut attack: AttackState) {
        // O contra-ataque e o que volta de uma defesa não passam por aqui: foram eles que
        // concederam o Bastião, e não o levam.
        attack.stamp = self.next_stamp();
        self.ready_melee(&mut attack);
        if self.pointing != Vec2::ZERO {
            attack.aim = self.pointing;
        } else {
            attack.aim = self.facing.vec();
        }
        attack.full_ki = self.rule.ki == crate::rules::MAX_KI;
        attack.still = self.deeds_b_still_now();
        // A skill já passou pela regra ao ser usada, e as emendas dela não contam de novo.
        if !matches!(attack.mv, Move::Skill(_)) {
            (attack.cast.boost, attack.cast.prepared) =
                self.rule_start(Strike::of(attack.mv), None);
        }
        let mut attack = self.keen(attack);
        quicken(&mut attack);
        self.action = Action::Attack(attack);
    }

    /// Um espinho, que sai sem tirar o jogador do que está fazendo.
    pub(crate) fn thorn(&mut self, sword: &SwordDef) -> AttackState {
        let mut thorn = AttackState::thorn(sword);
        if let Action::Thorns { cast, .. } = &self.action {
            thorn.cast = cast.clone();
        }
        self.keen(thorn)
    }

    /// A Precisão. Todo ataque do jogador passa por aqui uma vez, ao começar; estilhaços e brasas
    /// não são ataques. Sem chance, ou já crítico, não sorteia, para não deslocar os sorteios das
    /// peças.
    fn keen(&mut self, mut attack: AttackState) -> AttackState {
        let worn = attack.cast.worn.clone();
        let worn = worn.unwrap_or_else(|| self.outfit_for(attack.sword));
        attack.outfit = Some(worn.clone());
        if attack.mv == Move::Transition {
            attack.swap_power = self.swap_power();
        }
        attack.crit = self.pillar_crit(&worn.bonus, attack.crit);
        if attack.cast.prepared
            && worn.bonus.deed(Deed::MercyBlow)
            && !worn.bonus.pillars().forbids_crit()
        {
            attack.crit = true;
        }
        if !attack.crit && !worn.bonus.pillars().forbids_crit() {
            let chance = worn.bonus.get(AffixKind::Keen);
            if chance > 0.0 || worn.bonus.deed(Deed::HardTip) {
                let roll = crate::loot::roll(&mut self.dice);
                attack.crit_roll = roll;
                attack.crit = roll < chance;
            }
        }
        if worn.bonus.pillars().forbids_crit() {
            attack.crit = false;
        }
        if attack.cast.seed == 0 {
            attack.cast.seed = self.seed_from(&worn);
        }
        attack
    }

    /// A semente das chances de efeito de um ataque. Como a Precisão, sem chance não sorteia.
    fn seed_from(&mut self, worn: &Outfit) -> u64 {
        let any = [AffixKind::Burn, AffixKind::Poison, AffixKind::Bleed]
            .into_iter()
            .any(|kind| worn.bonus.sheet.get(kind) > 0.0);
        if !any {
            return 0;
        }
        let half = |dice: &mut Rng| dice.below(1 << 31) as u64;
        half(&mut self.dice) << 31 | half(&mut self.dice) | 1
    }

    /// O mesmo, para um golpe que não passa pelo começo de um ataque: a pancada do arco.
    pub(crate) fn chance_seed(&mut self, attack: &AttackState) -> u64 {
        let worn = self.outfit_for(attack.sword);
        self.seed_from(&worn)
    }

    /// Quanto a Velocidade de ataque desta arma multiplica o tempo de um golpe: 1 sem nenhuma.
    pub fn tempo(&self, sword: SwordId) -> f32 {
        1.0 / ((1.0 + self.stat_of(sword, AffixKind::Haste)) * self.deeds_b_attack_speed_mult())
    }

    /// Conta uma defesa bem-sucedida.
    pub(crate) fn defended(&mut self, events: &mut Vec<Event>) {
        if self.class == ClassId::Knight {
            self.gain_impact();
        }
        self.brace();
        self.steel_breath(events);
    }

    /// Volta a ficar livre, por exemplo depois de aparar.
    pub(crate) fn release(&mut self) {
        self.action = Action::Free;
    }

    /// Perde vida sem ser interrompido, atrás do bloqueio.
    pub(crate) fn chip(
        &mut self,
        amount: f32,
        dir: Vec2,
        resist: Option<AffixKind>,
        events: &mut Vec<Event>,
    ) {
        let amount = self.softened(amount, resist, events);
        self.push = Push::new(dir, HURT_PUSH / 2.0);
        self.lose_hp(amount, events);
    }

    /// Queima por estar em um fogo no chão: não empurra, não interrompe e não protege do resto.
    pub(crate) fn scorch(&mut self, amount: f32, resist: AffixKind, events: &mut Vec<Event>) {
        let amount = self.softened(amount, Some(resist), events);
        self.rule_hurt();
        events.push(Event::Scorched {
            amount: amount.round() as i32,
        });
        self.lose_hp(amount, events);
    }

    /// Leva um golpe sem parar o que está fazendo.
    pub(crate) fn endure(
        &mut self,
        amount: f32,
        resist: Option<AffixKind>,
        events: &mut Vec<Event>,
    ) {
        let amount = self.softened(amount, resist, events);
        self.safe = ticks(HURT_SAFE_S);
        self.rule_hurt();
        events.push(Event::Endured {
            amount: amount.round() as i32,
        });
        self.lose_hp(amount, events);
    }

    /// O que a espada guarda de um golpe que acertou. `first` vale para o primeiro alvo dele.
    pub(crate) fn remember(&mut self, sword: SwordId, mv: Move, first: bool) {
        match sword {
            SwordId::VentoRaso => self.soul.blow_wind(),
            SwordId::LuaPartida if first && mv == Move::Light(3) => self.soul.wax(),
            SwordId::MaosVazias if first => self.soul.warm(1),
            _ => {}
        }
    }

    /// Gasta uma parte da vida máxima sem matar, interromper ou contar como golpe levado.
    pub(crate) fn spend_life(&mut self, part: f32, events: &mut Vec<Event>) {
        if !self.alive() || part <= 0.0 {
            return;
        }
        self.pay_life(self.max_pool() * part, events);
    }

    /// Gasta vida para fortalecer o pesado. Devolve `false`, sem gastar, se isso a acabaria.
    fn give_blood(&mut self, events: &mut Vec<Event>) -> bool {
        let cost = self.max_pool() * BLOOD_COST;
        // O último ponto de vida nunca é gasto, então não conta como saldo.
        if self.pool() - 1.0 < cost {
            return false;
        }
        self.pay_life(cost, events);
        self.soul.spill(cost, self.max_hp * BLOOD_GAIN);
        true
    }

    /// Recupera vida, se ainda estiver de pé.
    pub(crate) fn heal(&mut self, amount: f32, events: &mut Vec<Event>) {
        if !self.alive() || amount <= 0.0 {
            return;
        }
        let before = self.hp;
        let amount = amount * self.heal_mult();
        self.hp = (self.hp + amount).min(self.max_hp);
        let amount = (self.hp - before).round() as i32;
        if amount > 0 {
            events.push(Event::Healed { amount });
        }
    }

    /// O que sobra de um golpe depois da Costela antiga, da Guarda, da resistência do tipo e da
    /// Casca Grossa. A resistência multiplica depois da Guarda; a Casca tira do que sobra.
    fn softened(&mut self, amount: f32, resist: Option<AffixKind>, events: &mut Vec<Event>) -> f32 {
        let after_guard = amount * (1.0 - self.stat(AffixKind::Guard));
        let after_res = match resist {
            Some(kind) => after_guard * (1.0 - self.stat(kind)),
            None => after_guard,
        } * self.deeds_b_damage_taken_mult();
        self.thick_hide(self.stone_guard(after_res), events)
    }

    fn lose_hp(&mut self, amount: f32, events: &mut Vec<Event>) {
        let to_life = self.soak(amount, events);
        let left = self.hp - self.mind_soak(to_life);
        self.hp = if left <= 0.0 && (self.not_today(events) || self.second_chance(events)) {
            1.0
        } else {
            left.max(0.0)
        };
        self.lose_streak();
        self.soul.lose_wind();
        if self.hp == 0.0 {
            self.action = Action::Dead;
            self.clear_sips();
            self.end_relic();
            self.pillars = PillarState::default();
            events.push(Event::Died);
        }
    }

    /// Recebe um golpe vindo da direção `dir`. Quem chama confere a invencibilidade.
    pub(crate) fn hurt(
        &mut self,
        amount: f32,
        dir: Vec2,
        resist: Option<AffixKind>,
        events: &mut Vec<Event>,
    ) {
        let amount = self.softened(amount, resist, events);
        self.push = Push::new(dir, HURT_PUSH);
        self.safe = ticks(HURT_SAFE_S);
        self.break_drink(events);
        self.action = Action::Hurt { t: 0 };
        self.rule_hurt();
        events.push(Event::PlayerHurt {
            amount: amount.round() as i32,
        });
        self.lose_hp(amount, events);
    }

    fn face(&mut self, stick: Vec2) {
        self.facing = Dir8::from_vec(stick).unwrap_or(self.facing);
    }

    fn recover_stamina(&mut self) {
        if self.stamina_wait > 0 {
            self.stamina_wait -= 1;
        } else {
            let rate = STAMINA_PER_S
                * (1.0 + self.stat(AffixKind::Rhythm))
                * self.deeds_b_stamina_regen_mult();
            self.stamina = (self.stamina + rate / TICK_RATE).min(self.max_stamina);
        }
    }

    /// Gasta fôlego e devolve `true`, ou devolve `false` sem gastar nada se não houver o bastante.
    pub(crate) fn spend(&mut self, cost: f32) -> bool {
        if cost <= 0.0 {
            return true;
        }
        if self.stamina < cost {
            return false;
        }
        self.stamina -= cost;
        self.stamina_wait = ticks(STAMINA_WAIT_S);
        true
    }
}
