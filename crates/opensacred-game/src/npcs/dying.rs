//! A creature's death (docs/re/fight.md): its dying clip and its body ([`Dies`], [`die`],
//! [`dying_ended`]), what it was and laid down ([`Corpse`], [`Stashed`]), a follower that rises
//! again ([`RisesAgain`]), the visions ([`Vision`], [`envision`]), and a creature's name
//! ([`Called`], [`name_of_creature`]).

use super::*;

/// An NPC that dies (the AI's state 9, `0x53E7C0`): it plays its dying clip once, and lies there;
/// it no longer thinks, walks or stands in the way.
#[derive(Component)]
pub struct Dies {
    /// Its dying clip, by its index among its model's dying clips, which [`die`] rolls as it
    /// starts to die ([`dying_choice`]); a body put back keeps the one it fell by.
    pub choice: u32,
    pub(super) played: bool,
    /// Whether a creature killed it, not the hero: it drops nothing (`0x533BA8`, #630), unless
    /// that creature is the hero's follower ([`Self::by_follower`]).
    pub by_creature: bool,
    /// Whether the creature that killed it follows the hero, hired or summoned, of the hero's
    /// list `+0x39C` (`0x4FC900`): it drops, as no player's kill (`drops`; seen in the original,
    /// #2804).
    pub by_follower: bool,
    /// Whether a non-player killer counts as the local hero for drop credit (`0x533BA8`;
    /// docs/re/items.md, "Who drops"): a creature carrying `+0x1F4` bit `0x40000` (effect 14,
    /// `Mind::turned`) or type 71 on side 7.
    pub drop_as_hero: bool,
    /// The non-player killer's `Creature.pak` type and level when a follower killed it without
    /// counting as the local hero (`0x533E2E`; docs/re/items.md, "How many drops, and the
    /// bonus").
    pub killed_by: Option<(u32, u32)>,
    /// Whether anyone killed it: a `SetHP` of 0, a summoned follower replaced or a lifetime's
    /// end kills nobody's, which the scripts' kills do not count (`0x534F60`, #1021).
    pub killed: bool,
    /// Whether it died suddenly, of no strike (the event 9's case `0x52F3C3`,
    /// `fight::SuddenDeath`, #4044): its death drops nothing, speaks no line, sheds no blood,
    /// counts in no region and raises no call of death's kills.
    pub sudden: bool,
    /// Whether its body goes with its death, leaving no corpse to lie, vanish or be raised:
    /// one of no dialogue that dies suddenly, hidden and destroyed (`sdk_DESTROY` at
    /// `0x52FA42`; `fight::SuddenDeath`, #4044).
    pub vanishes: bool,
    /// Whether it is an undead that rises again (`undead`, #1199): its death drops nothing,
    /// gives no experience and is no kill (`0x533C7F`, `0x534775`).
    pub rises: bool,
    /// Whether it died before and lies as it comes, a body that its dialogue holds put back with
    /// its sector or a save (#2457): it dies no more, its death unspoken, running no death's
    /// function, and lies as it fell at once.
    pub fallen: bool,
    /// How long it has lain already, in seconds, which its [`Stashed`] counts on from: a save's
    /// follower that lay to rise again (#2947).
    pub(super) lain: f32,
    /// Whether it plays no dying clip of its own, so that nothing waits for one's end: it died in
    /// a dying clip it played already ([`ScriptClip::dying`], `0x53EF2A`), or its model lacks the
    /// slot rolled (`0x53F2C3`–`0x53F2D5`, [`dying_choice`], #4397).
    pub clipless: bool,
}

impl Default for Dies {
    /// A death at someone's hands, by a strike or by the hero, which drops and counts.
    fn default() -> Self {
        Self {
            choice: 0,
            played: false,
            by_creature: false,
            by_follower: false,
            drop_as_hero: false,
            killed_by: None,
            killed: true,
            sudden: false,
            vanishes: false,
            rises: false,
            fallen: false,
            lain: 0.0,
            clipless: false,
        }
    }
}

impl Dies {
    /// Who killed it, as the kill's gains tell it apart: the hero, its follower or another
    /// creature ([`Self::by_creature`], [`Self::by_follower`]).
    pub fn killer(&self) -> opensacred_rules::kills::Killer {
        use opensacred_rules::kills::Killer;
        if !self.by_creature {
            Killer::Hero
        } else if self.by_follower {
            Killer::Follower
        } else {
            Killer::Creature
        }
    }

    /// A body that lies as it comes ([`Self::fallen`]).
    pub fn fallen() -> Self {
        Self {
            fallen: true,
            ..Self::unkilled()
        }
    }

    /// A body that lies as it comes ([`Self::fallen`]) and has lain `lain` seconds already: a
    /// save's follower that lay to rise again, which rises once it has lain its whole time
    /// (`followers::rise_again`, #2947).
    pub fn lying(lain: f32) -> Self {
        Self {
            lain,
            ..Self::fallen()
        }
    }

    /// A death at nobody's hands, which drops nothing (#1021).
    pub fn unkilled() -> Self {
        Self {
            by_creature: true,
            killed: false,
            ..Self::default()
        }
    }

    /// A death at a creature's hands.
    pub fn by_creature() -> Self {
        Self {
            by_creature: true,
            ..Self::default()
        }
    }
}

/// What a dead NPC was, which the Vampiress's awakening (1034) and a black magician's raising
/// (#1856) raise: its type, its `Creature.pak` class, whether it had a dialogue, the level it lies
/// on, whether it was hostile to the hero, its flags word, whose `0x2000` holds it lying
/// (`opensacred_rules::undead::LIES_ON`, `bodies`), and its script's spell (`+0x2B6`, 0 for none).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Corpse {
    pub creature: u32,
    pub class: u8,
    pub dialogue: bool,
    pub level: Level,
    pub hostile: bool,
    pub flags: u32,
    #[serde(default)]
    pub spell: u8,
}

/// A creature whose `+0x2B7` bit 8 a script's `0x6B` above 0 set ([`opensacred_rules::quests::npcs::RISES`]): a follower of the
/// hero rises 20 s after its death (`0x53FB40`, `followers::rise_again`, #2459), and at once as
/// it is let go, dead or alive (`followers::let_go`); the strikes leave one that follows no hero,
/// but where a hero's strike clears the mark (`fight::marked_after`, #3294).
#[derive(Component, Clone, Copy, Debug)]
pub struct RisesAgain;

/// A vision (the object's `+0x14` bit `0x200000`; docs/re/drawing.md, "The visions"): a creature
/// of the types `opensacred_rules::spells::VISIONS`, or one that a script's [`VISION`] marks
/// (#3064). It is drawn only in its look for as long as it lives (`skins::Overlay::Vision`), and
/// its body ends at once in sparks (`bodies`).
#[derive(Component, Clone, Copy, Debug)]
pub struct Vision;

/// Marks `entity`, a creature of the type `creature`, a vision ([`Vision`]) and gives it its look
/// for good (`skins`, #2519).
pub(super) fn envision(mut entity: bevy::ecs::system::EntityCommands, creature: u32) {
    let look = opensacred_rules::spells::vision(creature);
    entity.insert((
        Vision,
        crate::skins::Asked(crate::skins::Overlay::Vision(look), f32::INFINITY),
    ));
}

/// Gives `entity`, a living NPC, a vision's values (`opensacred_rules::fight::Base::vision`,
/// #4550): its fight's values made anew at its level with its effects ([`refit`]); one already a
/// vision is left as it is.
pub(super) fn fight_as_vision(world: &mut bevy::prelude::World, entity: Entity) {
    world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let mut creatures = world.query::<(
            (&mut ai::Mind, &mut fight::Combat, &mut Npc, &mut Arms),
            (&fight::Health, Option<&crate::effects::Effects>),
        )>();
        let Ok(((mut mind, mut combat, mut npc, mut arms), (health, effects))) =
            creatures.get_mut(world, entity)
        else {
            return;
        };
        if arms.base.0.vision {
            return;
        }
        arms.base.0.vision = true;
        let effects = effects
            .map(crate::effects::Effects::list)
            .unwrap_or_default();
        refit(
            &arms,
            health.level,
            &npcs.fight,
            &effects,
            (&mut mind, &mut combat, &mut npc),
        );
    });
}

/// The id of the text a fill's creature is called by, its `MakeGroup` rule's name, which
/// `FillSector` puts in the creature's key `+0x3C` ([`called_of`], #3071).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Called(pub u32);

/// The name of a creature of the type `creature` (`sdk_REFKEY`, `0x44A1C0`): the text of its
/// script's name `script`, else of the name its rule called it by (`called`), else its type's;
/// none where none has a text.
pub fn name_of_creature<'a>(
    texts: &'a crate::lines::Texts,
    (script, called): (Option<&ScriptName>, Option<&Called>),
    creature: u32,
) -> Option<&'a str> {
    script
        .and_then(|key| texts.named(crate::talk::resource(&key.0)))
        .or_else(|| called.and_then(|called| texts.id(called.0)))
        .or_else(|| texts.named(&creature.to_string()))
}

/// What a dead creature laid down as it died, which whatever lifts or raises it takes up again: a
/// `SetHP` or a queue of the scripts ([`lift`], #2477), its own rising again ([`RisesAgain`]),
/// the Vampiress's awakening (`followers::raise`, #3140): its mind and its place in the way, and
/// how long it has lain, in seconds.
#[derive(Component, Clone, Debug)]
pub struct Stashed {
    pub mind: ai::Mind,
    pub way: crowd::InTheWay,
    pub lain: f32,
}

/// Lays each dying NPC down: its dying clip once, its walk, its strike, its mind and its place in
/// the way gone, what it was kept ([`Corpse`]), its death's stamp put back where it dies beside a
/// soulcatcher ([`crate::bodies::PutBack`]), and its mind and place kept aside for whatever lifts
/// or raises it ([`Stashed`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn die(
    mut commands: Commands,
    mut dying: Query<(
        Entity,
        &Npc,
        &mut Dies,
        (Option<&ai::Mind>, Option<&crowd::InTheWay>),
        (Option<&Transform>, Option<&arrows::Size>),
        Option<&ScriptClip>,
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    catchers: Query<(&Transform, &hero::Body, &crate::effects::Effects), Without<Npc>>,
    (speed, settings, mut dice, graphs, factors): (
        Res<hero::GameSpeed>,
        Option<Res<crate::settings::Settings>>,
        ResMut<DyingDice>,
        Option<Res<Assets<AnimationGraph>>>,
        Option<Res<crate::motions::Factors>>,
    ),
) {
    let detail = crate::settings::detail(settings.as_deref());
    for (entity, npc, mut dies, (mind, way), (at, size), clip) in &mut dying {
        if dies.played {
            continue;
        }
        // A body that goes with its death lies not: it only stops (#4044).
        if dies.vanishes {
            commands
                .entity(entity)
                .remove::<(
                    Walk,
                    Strikes,
                    Talks,
                    Plays,
                    ScriptClip,
                    ClipActs,
                    crowd::InTheWay,
                    ai::Mind,
                )>()
                .remove::<(
                    crate::creature_casts::Casting,
                    crate::creature_casts::ScriptCast,
                    crate::creature_casts::ShotHeld,
                    crate::creature_arts::Ordered,
                    crate::creature_arts::Makes,
                    crate::creature_arts::Volley,
                    crate::creature_arts::Leaps,
                )>();
            dies.played = true;
            continue;
        }
        if let (Some(mind), Some(way)) = (mind, way) {
            bevy::log::debug!("npcs: {entity}, a {}, lies dead", mind.creature);
            commands.entity(entity).insert(Corpse {
                creature: mind.creature,
                class: mind.class,
                dialogue: mind.dialogue,
                level: way.level,
                hostile: mind.hostile(),
                flags: mind.flags,
                spell: mind.spell,
            });
            // Beside a soulcatcher's object 869 on its level, as its death is stamped
            // (`0x53E889`–`0x53E8F0`, #3387): every time counted from its death comes sooner.
            let size = size.map_or(arrows::size(0), |size| size.0);
            let beside = at.is_some_and(|at| {
                catchers.iter().any(|(catcher, body, effects)| {
                    crate::souls::catches(effects)
                        && body.level() == way.level
                        && opensacred_rules::undead::beside_soulcatcher(
                            (catcher.translation - at.translation).xz().length(),
                            size,
                        )
                })
            });
            if beside && !dies.fallen {
                let back = opensacred_rules::undead::soulcatcher_back(detail);
                bevy::log::debug!(
                    "npcs: {entity} dies beside a soulcatcher, its stamp {back} s back"
                );
                commands.entity(entity).insert(crate::bodies::PutBack(back));
            }
            // Kept aside for whatever lifts or raises it: a `SetHP` or a queue of the scripts
            // (#2477), its own rising again (#2459), the Vampiress's awakening, which raises the
            // corpse itself (#3140).
            commands.entity(entity).insert(Stashed {
                mind: mind.clone(),
                way: *way,
                lain: dies.lain,
            });
        }
        commands
            .entity(entity)
            .remove::<(
                Walk,
                Strikes,
                Talks,
                Plays,
                ClipActs,
                crowd::InTheWay,
                ai::Mind,
            )>()
            .remove::<(
                crate::creature_casts::Casting,
                crate::creature_casts::ScriptCast,
                crate::creature_casts::ShotHeld,
                crate::creature_arts::Ordered,
                crate::creature_arts::Makes,
                crate::creature_arts::Volley,
                crate::creature_arts::Leaps,
            )>();
        // Any clip other than a dying clip already in play is dropped so `script_clips` cannot
        // start a pending cast, parry, fidget, art or hit clip over the dying clip.
        if !clip.is_some_and(ScriptClip::dying) {
            commands.entity(entity).remove::<ScriptClip>();
        }
        // A creature of the class 5 at its last death plays no dying clip: it burns away,
        // bursts or vanishes (`0x53F31D`, #1199, #1260).
        if mind.is_some_and(|mind| mind.class == opensacred_rules::undead::CLASS) && !dies.rises {
            dies.played = true;
            continue;
        }
        // Dead in a dying clip it plays already, it is asked none, that clip playing on
        // (`0x53EF2A`, #4397).
        if clip.is_some_and(ScriptClip::dying) {
            bevy::log::debug!("npcs: {entity} dies in the dying clip it plays");
            dies.clipless = true;
            dies.played = true;
            continue;
        }
        let (Some(graph), Some(player)) = (&npc.graph, npc.player) else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player) else {
            continue;
        };
        // Its dying clip rolled at its death (`0x53EF90`–`0x53F31D`, #3400); a body put back
        // lies by the one it fell by.
        if !dies.fallen
            && let Some(mind) = mind
        {
            let slots: Vec<u16> = graph.dying.iter().map(|&(slot, _)| slot).collect();
            let choice = dying_choice(mind.creature, &slots, mind.rides, &mut dice.0);
            dies.clipless = choice.is_none();
            dies.choice = choice.unwrap_or(0);
        }
        if dies.clipless {
            bevy::log::debug!("npcs: {entity} has no dying clip of the slot rolled");
            dies.played = true;
            continue;
        }
        if let Some(&(slot, node)) = graph
            .dying
            .get(usize::try_from(dies.choice).unwrap_or(0) % graph.dying.len().max(1))
        {
            bevy::log::debug!("npcs: {entity} dies by its slot {slot}");
            // A body put back lies as it fell: its clip run through in a frame.
            let (blend, speed) = if dies.fallen {
                (Duration::ZERO, FALLEN_SPEED)
            } else {
                let factor = factors.as_deref().map_or(1.0, |factors| {
                    factors.of_node(graphs.as_deref(), &graph.graph, node)
                });
                (BLEND, speed.0 * factor)
            };
            transitions.play(&mut player, node, blend).set_speed(speed);
        }
        dies.played = true;
    }
}

/// Whether the dying clip that `dies` chose of `npc` has ended, as its `+0x14` bit `0x2000000`
/// clears once its clip has ended (docs/re/fight.md, "The bodies' end", #3082): at once where it
/// plays none ([`Dies::clipless`]), and on the screen or off it
/// (docs/decisions/fight.md, "Bodies off the screen end at their time").
pub(crate) fn dying_ended(npc: &Npc, dies: &Dies, players: &Query<&AnimationPlayer>) -> bool {
    if dies.clipless {
        return true;
    }
    let (Some(graph), Some(player)) = (&npc.graph, npc.player) else {
        return true;
    };
    let index = usize::try_from(dies.choice).unwrap_or(0) % graph.dying.len().max(1);
    let Some(&(_, node)) = graph.dying.get(index) else {
        return true;
    };
    players
        .get(player)
        .ok()
        .and_then(|player| player.animation(node))
        .is_none_or(bevy::animation::ActiveAnimation::is_finished)
}
