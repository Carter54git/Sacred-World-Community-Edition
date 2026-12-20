//! The objects that strike about themselves: [`Aura`], whom it strikes ([`Strikes`]), a trap's
//! factor and a gust's disarming ([`TrapFactor`], [`Disarms`]), the areas' objects made
//! ([`strikes_about()`]) with their loops ([`area_loop`]), the fear's ([`fear_objects`]), and
//! their run, [`strike`] (docs/re/arts.md, "The objects' actions", "The objects' hits").

use super::*;

/// An object that strikes about itself once a [`BEAT`] for its time (`opensacred_rules::spells::
/// area`): its caster, the bearer it follows, if any, its reach, the classes it strikes alone,
/// its damages, if any, the effects it gives a creature it strikes that holds none keyed by its
/// spell `key` (the Daemon's fear's), the level it strikes on, its time left and its cooldown.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[component(on_insert = Aura::marked)]
#[serde(rename = "SpellAura")]
pub(super) struct Aura {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    #[serde(with = "crate::names::optional")]
    pub(super) follows: Option<Entity>,
    pub(super) reach: f32,
    /// Its area's classes, which a save keeps by its key ([`SpellObject::Aura`]).
    #[serde(skip)]
    pub(super) classes: &'static [u8],
    pub(super) damages: Option<[f32; 4]>,
    pub(super) gives: Vec<(Effect, f32)>,
    pub(super) key: u16,
    pub(super) level: Level,
    pub(super) left: f32,
    pub(super) cooldown: f32,
    /// Whom it strikes: about itself, the creature it follows alone (the choir's), or one
    /// creature at random by the hellfire's choice.
    pub(super) strikes: Strikes,
}

impl Aura {
    /// Marks an aura that follows nothing to end as its sector leaves the 3 × 3 about the hero
    /// (`sectors::EndsIdle`); one that follows its bearer goes with it
    /// (docs/decisions/spawning.md, "Following effects go with their bearers").
    fn marked(
        mut world: bevy::ecs::world::DeferredWorld,
        context: bevy::ecs::lifecycle::HookContext,
    ) {
        if world
            .get::<Aura>(context.entity)
            .is_some_and(|aura| aura.follows.is_none())
        {
            world
                .commands()
                .entity(context.entity)
                .insert(crate::sectors::EndsIdle);
        }
    }
}

/// The factor of the strikes of a trap's aura, the ground's poison 1052's
/// (`fight::Rules::trap_factor`, `0x5AC6E9`); 1 for an aura without it.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct TrapFactor(pub(super) f32);

/// The level of a gust's spell, whose object disarms the creatures it strikes by its roll
/// (`spells::gust_disarms`, #2298).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Disarms(pub(super) u32);

/// Whom an [`Aura`] strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
// Named apart from the bolts' strikes (`bolts::Strikes`), which the saves' layouts trace by name
// (#4097); RON writes no names.
#[serde(rename = "AuraStrikes")]
pub(super) enum Strikes {
    About,
    Bearer,
    OneAtRandom,
}

/// The loops of the areas' objects while they live, by their spells: the holy light's
/// `SERA_HEILIGES_LICHT_LOOP` (804, `0x7816A0`), the blades of light's `SERA_KLINGENWALL_LOOP`
/// (814, `0x784C90`) and the gust's twister's `MAGE_WIRBELWIND_LOOP` (826, `0x788D90`); the light's
/// (817) and the fire skin's (821) objects play none.
pub(super) fn area_loop(spell: u16) -> Option<u32> {
    match spell {
        spells::HOLY_LIGHT => Some(2031),
        spells::BLADES_OF_LIGHT => Some(2036),
        spells::GUST => Some(2017),
        _ => None,
    }
}

/// Makes the Daemon's fear's five objects about `here`, on her level (`0x528024`): each strikes
/// about itself with what the fear `gives` for its life and the fade of its look after it, as
/// long as its system lives (`spells::FEAR_FADES`, `0x5AFD26`).
pub(super) fn fear_objects(
    commands: &mut Commands,
    (caster, here, on): (Entity, Vec3, Level),
    gives: Vec<(Effect, f32)>,
) {
    for k in 0..5u8 {
        let angle = spells::FEAR_ANGLE + spells::FEAR_STEP * f32::from(k);
        let at = here + Vec3::new(angle.cos(), 0.0, angle.sin()) * spells::FEAR_FROM;
        commands.spawn((
            Aura {
                caster,
                follows: None,
                reach: spells::FEAR_REACH,
                classes: &[],
                damages: None,
                gives: gives.clone(),
                key: spells::FEAR,
                level: on,
                left: spells::FEAR_LIFE + spells::FEAR_FADES,
                cooldown: 0.0,
                strikes: Strikes::About,
            },
            Transform::from_translation(at),
            Visibility::Inherited,
            // It looks as its system (`hell_screams`), which fades out as it strikes on.
            crate::hell_screams::Look {
                seconds: spells::FEAR_LIFE,
                level: on,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Makes the object of an area's spell (`spells::area`), the hero's or a creature's (#1855): it
/// strikes about itself at `centre`, or about the bearer it follows, for the record's value 0 in
/// seconds what is hostile to its caster, its loop at it ([`area_loop`]).
pub(crate) fn strikes_about(
    commands: &mut Commands,
    (record, level): (&opensacred_data::tables::Spell, u32),
    (caster, follows, on): (Entity, Option<Entity>, Level),
    centre: Vec3,
    damages: [f32; 4],
) {
    let Some(area) = spells::area(record.id) else {
        return;
    };
    let mut made = commands.spawn((
        Aura {
            caster,
            follows,
            reach: area.reach,
            classes: area.classes,
            damages: Some(damages),
            gives: Vec::new(),
            key: record.id,
            level: on,
            left: fight_seconds(spells::value(record, 0, level)),
            cooldown: 0.0,
            strikes: Strikes::About,
        },
        Transform::from_translation(centre),
        Visibility::Inherited,
        DespawnOnExit(AppState::InGame),
    ));
    if let Some(sound) = area_loop(record.id) {
        made.insert(crate::hums::Hum(sound));
    }
    // The holy light, the blades of light, the fire skin, the light and the gust look as their
    // systems (`holy_lights`, `light_blades`, `fire_skins`, `magic_lights`, `twisters`).
    if record.id == spells::HOLY_LIGHT {
        made.insert(crate::holy_lights::Look(fight_seconds(spells::value(
            record, 0, level,
        ))));
    } else if record.id == spells::BLADES_OF_LIGHT {
        made.insert(crate::light_blades::Look(caster));
    } else if record.id == FIRE_SKIN {
        made.insert(crate::fire_skins::Look::Skin {
            hero: true,
            bearer: follows,
        });
        if let Some(bearer) = follows {
            commands.entity(bearer).insert(crate::skins::Asked(
                crate::skins::Overlay::Lava,
                fight_seconds(spells::value(record, 0, level)),
            ));
        }
    } else if record.id == spells::LIGHT {
        // Its light at night its second value (`0x7850D0`, the caster's factor 1.0 a hero's).
        made.insert(crate::magic_lights::Look {
            light: fight_seconds(spells::value(record, 1, level)),
            bearer: follows,
        });
    } else if record.id == spells::GUST {
        made.insert(Disarms(level));
        made.insert(crate::twisters::Look {
            bearer: follows,
            seconds: fight_seconds(spells::value(record, 0, level)),
        });
    }
}

/// Runs each object that strikes about itself: it goes with its bearer, ends with its time, its
/// bearer or its caster gone from the world ([`fight::caster_here`]), strikes nothing while its
/// bearer stands off the timer (`sectors::OffTimer`), and once its cooldown is over strikes the
/// creatures on its level that are
/// hostile to the hero, alive, of its classes where it names some, and nearer it than its reach
/// and their size, each with the fight's sure strike of its damages or its effects, then waits a
/// [`BEAT`] (`0x5A85A8`, `0x5AB490`, `0x5ABD80`); the choir's strikes the creature it follows
/// alone, and the hellfire one creature at random ([`Strikes`]). A creature's strikes its foes
/// within its reach and their size, the hero and its followers among them
/// ([`fight::object_foes`]). A trap's strikes take its factor, the hero's and a creature's
/// alike ([`TrapFactor`]).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub(super) fn strike(
    mut commands: Commands,
    (time, heights): (Res<Time>, Res<crate::terrain::Heights>),
    mut dice: ResMut<Dice>,
    heroes: Query<&GlobalTransform, (With<Body>, Without<Aura>)>,
    mut auras: Query<(
        Entity,
        &mut Aura,
        &mut Transform,
        Option<&Disarms>,
        Option<&TrapFactor>,
    )>,
    bearers: Query<
        (&GlobalTransform, Has<crate::sectors::OffTimer>),
        (Without<Aura>, Without<Dies>),
    >,
    (bodies, minds): (
        Query<(Entity, &GlobalTransform, &Body, &Health), Without<Dies>>,
        Query<&ai::Mind>,
    ),
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
            Option<&Effects>,
        ),
        (Without<Body>, Without<Aura>, Without<Dies>),
    >,
    (mut hits, mut gifts): (MessageWriter<fight::Hit>, MessageWriter<fight::Gift>),
) {
    let dt = time.delta_secs();
    // The creatures given an effect keyed by a spell in this frame, which the adder would find
    // holding it for the next object.
    let mut given: Vec<(Entity, u16)> = Vec::new();
    for (entity, mut aura, mut transform, disarms, factor) in &mut auras {
        let share = factor.map_or(1.0, |factor| factor.0);
        aura.left -= dt;
        let bearer = aura.follows.map(|bearer| bearers.get(bearer));
        let caster = (
            bodies.contains(aura.caster),
            minds.get(aura.caster).ok().map(|mind| &mind.thinks),
        );
        if aura.left <= 0.0
            || bearer.as_ref().is_some_and(Result::is_err)
            || !fight::caster_here(caster)
        {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(Ok((bearer, _))) = bearer {
            transform.translation = bearer.translation();
        }
        aura.cooldown = (aura.cooldown - dt).max(0.0);
        // A bearer off the timer takes it off with its sector: it strikes nothing while its time
        // and its cooldown run on, and strikes at once as its bearer runs again where its
        // cooldown ran out (docs/re/effects.md, "The set-up: one system per type").
        let idle = matches!(bearer, Some(Ok((_, true))));
        if aura.cooldown > 0.0 || idle {
            continue;
        }
        let centre = transform.translation.xz();
        let hero = heroes.iter().next().map(|at| at.translation().xz());
        if aura.strikes == Strikes::OneAtRandom {
            // The hellfire: one creature at random among those near the hero and it, weighed
            // by a ranged weapon and a caster's mark (#3432), else among those within its reach
            // (`0x5AFF86`).
            let alive = |(_, at, way, mind, health, ..): &(
                Entity,
                &GlobalTransform,
                &InTheWay,
                &ai::Mind,
                &Health,
                Option<&arrows::Size>,
                Option<&Effects>,
            )| {
                way.creature
                    && way.level == aura.level
                    && mind.hostile()
                    && health.current > 0
                    && at.translation().y.is_finite()
            };
            let mut weighed: Vec<(Entity, u32)> = creatures
                .iter()
                .filter(|c| alive(c))
                .filter(|(_, at, ..)| {
                    let d = at.translation().xz() - centre;
                    hero.is_some_and(|hero| {
                        (at.translation().xz() - hero).length() <= spells::HELLFIRE_HERO
                    }) && d.x.abs() <= spells::HELLFIRE_BOX
                        && d.y.abs() <= spells::HELLFIRE_BOX
                })
                .map(|(target, _, _, mind, ..)| {
                    (
                        target,
                        spells::hellfire_weight(mind.ranged, mind.mark(), mind.spell),
                    )
                })
                .collect();
            if weighed.is_empty() {
                weighed = creatures
                    .iter()
                    .filter(|c| alive(c))
                    .filter(|(_, at, .., size, _)| {
                        (at.translation().xz() - centre).length()
                            < aura.reach + size.map_or(arrows::size(0), |size| size.0)
                    })
                    .map(|(target, ..)| (target, 1))
                    .collect();
            }
            let total: u32 = weighed.iter().map(|&(_, w)| w).sum();
            if total == 0 {
                continue;
            }
            let mut roll = dice.0.below(total);
            let picked = weighed.iter().find(|&&(_, w)| {
                let here = roll < w;
                roll = roll.saturating_sub(w);
                here
            });
            // Its beam's line from it to the target, which a cell it may not pass cuts short
            // and the strike with it (`0x5B0259`, `0x604030`, #2123).
            let reaches = |target: Entity| {
                creatures.get(target).is_ok_and(|(_, at, ..)| {
                    crate::paths::laser_reaches(transform.translation, at.translation(), |cell| {
                        heights.passes(cell, aura.level)
                    })
                })
            };
            // Its laser beam from its ball over its point to the target's neck, as far as
            // its line reaches (`0x5B0259`, `beams`, #2119), its ball not wobbling
            // (docs/decisions/drawing.md, "Demon fire's light without its wobble").
            if let Some(&(target, _)) = picked {
                crate::beams::lay(
                    &mut commands,
                    (
                        crate::beams::End::At(
                            transform.translation
                                + Vec3::Y
                                    * opensacred_rules::particles::DEMON_FIRE_HEIGHT
                                    * crate::iso::MODEL_SCALE,
                        ),
                        crate::beams::End::neck(target),
                    ),
                    opensacred_rules::particles::LASER_BEAM,
                );
            }
            if let (Some(&(target, _)), Some(damages)) = (picked, aura.damages)
                && reaches(target)
            {
                debug!("spells: the hellfire strikes {target} for {damages:?}");
                hits.write(fight::Hit {
                    attacker: aura.caster,
                    target,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: opensacred_rules::spells::warded(aura.key),
                    object: true,
                });
            }
            aura.cooldown = BEAT;
            continue;
        }
        // A creature's (#1854) strikes its foes, the hero and its followers among them.
        if !bodies.contains(aura.caster) {
            let caster = (aura.caster, false, minds.get(aura.caster).ok());
            let struck: Vec<Entity> = fight::object_foes(
                caster,
                bodies
                    .iter()
                    .map(|(hero, at, body, health)| (hero, at.translation(), body, health)),
                creatures
                    .iter()
                    .map(|(target, at, way, mind, health, size, _)| {
                        (target, at.translation(), way, mind, health, size)
                    }),
                aura.level,
            )
            .into_iter()
            .filter(|&(_, at, size)| (at - centre).length() < aura.reach + size)
            .map(|(target, ..)| target)
            .collect();
            for target in struck {
                // The fire skin sets each target's head burning (`0x5AD4F0`).
                if aura.key == FIRE_SKIN {
                    crate::burning_bones::burn(&mut commands, target);
                }
                if let Some(damages) = aura.damages {
                    debug!(
                        "spells: {entity} of {} strikes {target} at {share}",
                        aura.caster
                    );
                    hits.write(fight::Hit {
                        attacker: aura.caster,
                        target,
                        share,
                        ranged: false,
                        art: None,
                        fixed: Some(damages),
                        kind: fight::Kind::Plain,
                        word: fight::Word::None,
                        ward: opensacred_rules::spells::warded(aura.key),
                        object: true,
                    });
                }
                aura.cooldown = BEAT;
            }
            continue;
        }
        let only = (aura.strikes == Strikes::Bearer)
            .then_some(aura.follows)
            .flatten();
        let struck: Vec<Entity> = creatures
            .iter()
            .filter(|(target, at, way, mind, health, size, _)| {
                only.is_none_or(|only| only == *target)
                    && way.creature
                    && way.level == aura.level
                    && mind.hostile()
                    && health.current > 0
                    && (aura.classes.is_empty() || aura.classes.contains(&mind.class))
                    && (only.is_some()
                        || (at.translation().xz() - centre).length()
                            < aura.reach + size.map_or(arrows::size(0), |size| size.0))
            })
            .map(|(target, .., effects)| {
                (target, effects.is_some_and(|e| e.holds_any(&[aura.key])))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|(target, keyed)| {
                let keyed = keyed || given.contains(&(target, aura.key));
                (aura.damages.is_some() || !keyed).then_some(target)
            })
            .collect();
        if struck.is_empty() {
            continue;
        }
        for target in struck {
            if aura.key == FIRE_SKIN {
                crate::burning_bones::burn(&mut commands, target);
            }
            // The gust's roll to disarm each (`0x5ACFEF`, #2298).
            if let Some(&Disarms(spell)) = disarms
                && let Ok((.., health, _, _)) = creatures.get(target)
                && spells::gust_disarms(spell, health.level, &mut dice.0)
            {
                commands.queue(move |world: &mut World| crate::npcs::disarm(world, target));
            }
            if let Some(damages) = aura.damages {
                debug!("spells: {entity} strikes {target} for {damages:?} at {share}");
                hits.write(fight::Hit {
                    attacker: aura.caster,
                    target,
                    share,
                    ranged: false,
                    art: None,
                    fixed: Some(damages),
                    kind: fight::Kind::Plain,
                    word: fight::Word::None,
                    ward: opensacred_rules::spells::warded(aura.key),
                    object: true,
                });
            }
            if !aura.gives.is_empty() && !given.contains(&(target, aura.key)) {
                // An object whose strike asks the magic defence asks it for what it gives in
                // place of a strike too, the fear's (`0x561860`, #3078).
                if opensacred_rules::spells::warded(aura.key) {
                    gifts.write(fight::Gift {
                        caster: aura.caster,
                        target,
                        gives: aura.gives.clone(),
                    });
                } else {
                    give(&mut commands, target, aura.gives.clone());
                }
                given.push((target, aura.key));
            }
        }
        aura.cooldown = BEAT;
    }
}
