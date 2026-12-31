use super::*;

#[test]
fn the_knock_marks_are_two_bits_the_second_a_marked_deaths_too() {
    let none = KnockMarks::default();
    assert_eq!((none.count(), none.second()), (0, false));
    // The first knock-down sets the first, the second the second: a third falls no more.
    let once = none.knocked();
    assert_eq!((once.count(), once.second()), (1, false));
    let twice = once.knocked();
    assert_eq!((twice.count(), twice.second()), (2, true));
    // A marked death sets the second alone, which a later knock-down's first completes.
    let marked = none.marked();
    assert_eq!((marked.count(), marked.second()), (1, true));
    assert_eq!(marked.knocked(), twice);
    assert_eq!(once.marked(), twice);
}

#[test]
fn a_hero_rising_a_level_keeps_its_effects_part_of_its_values() {
    let mut world = World::new();
    world.init_resource::<Messages<crate::sfx::Play>>();
    world.insert_resource(Rules::default());
    world.init_resource::<Experience>();
    world.resource_mut::<Experience>().level = 5;
    let base = opensacred_rules::fight::Base {
        attributes: [30, 20, 20, 25, 10, 10],
        ..opensacred_rules::fight::Base::default()
    };
    // The effect 1, `A`'s multiplier, half again.
    let mut effects = crate::effects::Effects::default();
    effects.add(opensacred_rules::fight::Effect::new(1, 0.5), 60.0);
    let rules = opensacred_rules::fight::Rules::default();
    let hero = world
        .spawn((
            Body::standing(),
            Base(base),
            Combat(opensacred_rules::fight::combat(
                &base,
                4,
                Holds::default(),
                &[],
                &rules,
            )),
            Health {
                current: 50,
                most: 50,
                level: 4,
            },
            Regenerates(opensacred_rules::fight::Regenerates::new(0.0)),
            effects.clone(),
        ))
        .id();
    world.run_system_cached(level_up).unwrap();
    world.flush();
    let skills = hero_skills(&base, 5, &Holds::default());
    let with = opensacred_rules::fight::combat_with(
        &base,
        5,
        Holds::default(),
        &skills,
        &effects.list(),
        &rules,
    );
    let without = combat(&base, 5, Holds::default(), &skills, &rules);
    let attack = world.get::<Combat>(hero).unwrap().0.attack;
    assert!(
        (attack - with.attack).abs() < 1e-4,
        "{attack} {}",
        with.attack
    );
    assert!(attack > without.attack);
    assert_eq!(world.get::<Health>(hero).unwrap().level, 5);
}

#[test]
fn the_scripts_mark_spares_a_creature_without_a_hero_for_its_master() {
    // Marked, no hero its master: a creature's strike leaves it; a hero's clears the mark
    // from one of no dialogue nor function and harms it, but not from one of a dialogue or a
    // function.
    assert_eq!(
        marked_after(true, (false, false), (false, false, false)),
        (true, true)
    );
    assert_eq!(
        marked_after(true, (true, false), (false, false, false)),
        (false, false)
    );
    assert_eq!(
        marked_after(true, (true, false), (false, true, false)),
        (true, true)
    );
    assert_eq!(
        marked_after(true, (true, false), (false, false, true)),
        (true, true)
    );
    // A hero its master: the mark stays and spares nothing.
    assert_eq!(
        marked_after(true, (true, false), (true, false, false)),
        (true, false)
    );
    // Unmarked: harmed, but Sharifa takes the mark at every strike, a hero's too.
    assert_eq!(
        marked_after(false, (false, false), (false, false, false)),
        (false, false)
    );
    assert_eq!(
        marked_after(false, (true, true), (false, false, false)),
        (true, true)
    );
    assert_eq!(
        marked_after(true, (true, true), (false, false, false)),
        (true, true)
    );
    assert_eq!(
        marked_after(false, (false, true), (true, false, false)),
        (true, false)
    );
}

#[test]
fn an_immortal_takes_the_hits_but_keeps_its_health() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[20.0, 30.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let health = Health {
        current: 1_000_000,
        most: 1_000_000,
        level: 1,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let hero = world.spawn((combat, GlobalTransform::default())).id();
    let mortal = world
        .spawn((combat, health, GlobalTransform::default()))
        .id();
    let immortal = world
        .spawn((combat, health, GlobalTransform::default(), Immortal))
        .id();
    // One that the scripts mark to rise again, of no hero for its master, which a creature's
    // strikes leave (#3294).
    let marked = world
        .spawn((
            combat,
            health,
            GlobalTransform::default(),
            crate::npcs::RisesAgain,
        ))
        .id();
    for target in [mortal, immortal, marked] {
        for _ in 0..50 {
            world.write_message(Hit {
                attacker: hero,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: None,
                kind: Kind::Plain,
                word: Word::None,
                ward: false,
                object: false,
                weapon: None,
            });
        }
    }
    app.update();
    let current = |entity| app.world().get::<Health>(entity).unwrap().current;
    assert!(current(mortal) < health.current);
    assert_eq!(current(immortal), health.current);
    assert_eq!(current(marked), health.current);
    assert!(app.world().get::<crate::npcs::RisesAgain>(marked).is_some());
}

/// One strike of fixed damage at a creature of 100 health (immortal where `immortal`), her bats by
/// their types, their healths and whether they are hers, spawned in that order: her health after
/// it, her bats', and the bursts at the bats that the guard passed.
fn struck_with_bats(
    bats: &[(u32, u32, bool)],
    immortal: bool,
) -> (Option<u32>, Vec<Option<u32>>, usize) {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[20.0, 30.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let health = |current| Health {
        current,
        most: 1000,
        level: 1,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::hit_sparks::Guarded>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let foe = world.spawn((combat, GlobalTransform::default())).id();
    let her = world
        .spawn((combat, health(100), GlobalTransform::default()))
        .id();
    if immortal {
        world.entity_mut(her).insert(Immortal);
    }
    let another = world
        .spawn((combat, health(100), GlobalTransform::default()))
        .id();
    let bats: Vec<Entity> = bats
        .iter()
        .map(|&(kind, current, hers)| {
            let mut mind = crate::ai::Mind::new(
                Vec3::ZERO,
                opensacred_rules::minds::FOLLOWS,
                (false, false),
                None,
                [10.0, 20.0],
                (kind, 0),
            );
            mind.bat_marked(opensacred_rules::arts::bat_mark(kind));
            let master = if hers { her } else { another };
            world
                .spawn((
                    combat,
                    health(current),
                    GlobalTransform::default(),
                    mind,
                    crate::followers::Follower::of(master),
                ))
                .id()
        })
        .collect();
    world.write_message(Hit {
        attacker: foe,
        target: her,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([30.0, 0.0, 0.0, 0.0]),
        kind: Kind::Plain,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    let world = app.world();
    let current = |entity| world.get::<Health>(entity).map(|health| health.current);
    let bursts = world
        .resource::<Messages<crate::hit_sparks::Guarded>>()
        .iter_current_update_messages()
        .count();
    let held: Vec<Option<u32>> = bats.iter().map(|&bat| current(bat)).collect();
    (current(her), held, bursts)
}

#[test]
fn her_guarding_bat_takes_a_strike_at_her_on_itself_and_her_others_and_anothers_guard_nothing() {
    // docs/re/arts.md, "The Vampiress's", the guard: each of her followers of the flags' bit
    // `minds::FOLLOWS` and the mark's bit `arts::BAT_GUARDS`, with its burst: a damage below its
    // health falls on that health; else its health is lifted from the damage, the bat losing
    // nothing; her health rises by what was taken.
    let (Some(alone), ..) = struck_with_bats(&[], false) else {
        panic!("she has a health");
    };
    let damage = 100 - alone;
    assert!(damage > 10, "{damage}");
    assert_eq!(
        struck_with_bats(&[(596, 1000, true)], false),
        (Some(100), vec![Some(1000 - damage)], 1)
    );
    assert_eq!(
        struck_with_bats(&[(596, 10, true)], false),
        (Some(alone + 10), vec![Some(10)], 1)
    );
    // Her blood bat and another's guarding bat guard nothing.
    assert_eq!(
        struck_with_bats(&[(594, 1000, true), (596, 1000, false)], false),
        (Some(alone), vec![Some(1000), Some(1000)], 0)
    );
    // Under god mode (Immortal), the guarding bat still takes its share and bursts (#5381).
    assert_eq!(
        struck_with_bats(&[(596, 1000, true)], true),
        (Some(100 + damage), vec![Some(1000 - damage)], 1)
    );
}

#[test]
fn her_guarding_bats_take_a_strike_at_her_in_her_lists_order() {
    let (Some(alone), ..) = struck_with_bats(&[], false) else {
        panic!("she has a health");
    };
    let damage = 100 - alone;
    assert_eq!(
        struck_with_bats(&[(596, 10, true), (596, 1000, true)], false),
        (
            Some(100 - 10),
            vec![Some(10), Some(1000 - (damage - 10))],
            2
        )
    );
}

#[test]
fn a_whirlwinds_knock_holds_the_hero_before_its_bolts_strike_so_that_its_blow_is_0() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[20.0, 30.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let mummy = world.spawn((combat, GlobalTransform::default())).id();
    let hero = || (combat, health, GlobalTransform::default(), Body::standing());
    let (held, free) = (world.spawn(hero()).id(), world.spawn(hero()).id());
    // The bolt's knock, in the frame of its strike, before the strike is resolved.
    crate::knock_down::hold(&mut world.commands(), held, mummy, 80.0);
    world.flush();
    assert!(world.get::<crate::knock_down::KnockHeld>(held).is_some());
    for target in [held, free] {
        world.write_message(Hit {
            attacker: mummy,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([8.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: true,
            weapon: None,
        });
    }
    app.update();
    let current = |entity| app.world().get::<Health>(entity).unwrap().current;
    assert_eq!(current(held), health.current);
    assert!(current(free) < health.current, "{}", current(free));
}

#[test]
fn a_burn_that_kills_kills_for_nobody_and_names_no_attacker() {
    // docs/re/arts.md, "The Gladiator's", 1016: the resolution takes no attacker for nobody's
    // strike: its dead one gives no experience, and its struck one turns on nobody.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Burn>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Rules>()
        .add_systems(Update, burn);
    let health = Health {
        current: 5,
        most: 5,
        level: 1,
    };
    let goblin = app
        .world_mut()
        .spawn((fighter(0.0, 0.0, 0.0), health, GlobalTransform::default()))
        .id();
    app.world_mut().write_message(Burn {
        target: goblin,
        damages: [12.0, 0.0, 0.0, 0.0],
    });
    app.update();
    let dies = app.world().get::<Dies>(goblin).expect("the goblin dies");
    assert!(!dies.killed);
    let struck: Vec<Struck> = app
        .world()
        .resource::<Messages<Struck>>()
        .iter_current_update_messages()
        .copied()
        .collect();
    assert_eq!(struck.len(), 1);
    assert_eq!(struck[0].attacker, None);
}

#[test]
fn a_burn_does_0_to_a_hero_knocked_down_or_held_by_a_knock_back() {
    // docs/re/fight.md, "A knock-down": a player held (`+0x200` bit `0x40000`), lying or
    // knocked back, takes any blow's damage as 0, nobody's too.
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 0.0,
        defence: 0.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 0.0,
        defence_base: 0.0,
    });
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Burn>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Rules>()
        .add_systems(Update, burn);
    let world = app.world_mut();
    let hero = || (combat, health, GlobalTransform::default(), Body::standing());
    let downed = Downed {
        left: 5.0,
        from: Vec3::ZERO,
        thrown: 0.0,
    };
    let lying = world.spawn((hero(), downed)).id();
    let held = world
        .spawn((hero(), crate::knock_down::KnockHeld(3.0)))
        .id();
    let free = world.spawn(hero()).id();
    for target in [lying, held, free] {
        world.write_message(Burn {
            target,
            damages: [50.0, 0.0, 0.0, 0.0],
        });
    }
    app.update();
    let current = |entity| app.world().get::<Health>(entity).unwrap().current;
    assert_eq!(current(lying), health.current);
    assert_eq!(current(held), health.current);
    assert!(current(free) < health.current, "{}", current(free));
}

#[test]
fn a_bearer_of_set_56_takes_no_poison() {
    // docs/re/sets.md §5: the effects' adder refuses an effect 30 to a bearer of the stats'
    // `+0x148` bit `0x10`, which set 56 sets at seven pieces.
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 0.0,
        defence: 0.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0, 0.0, 0.0, 10.0],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 0.0,
        defence_base: 0.0,
    });
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Burn>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Rules>()
        .add_systems(Update, burn);
    let world = app.world_mut();
    let wearing = |flags| {
        Holding(opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::Stats {
                flags,
                ..Default::default()
            },
            ..Default::default()
        })
    };
    let spawn = |world: &mut World, flags| {
        world
            .spawn((combat, health, GlobalTransform::default(), wearing(flags)))
            .id()
    };
    let immune = spawn(world, opensacred_rules::set_bonuses::NO_POISON);
    let plain = spawn(world, 0);
    for target in [immune, plain] {
        world.write_message(Burn {
            target,
            damages: [0.0, 0.0, 0.0, 500.0],
        });
    }
    app.update();
    let poisoned = |entity| {
        app.world()
            .get::<crate::effects::Effects>(entity)
            .is_some_and(|effects| effects.holds(opensacred_rules::fight::effects::SLOWS))
    };
    assert!(!poisoned(immune));
    assert!(poisoned(plain));
}

#[test]
fn a_split_blow_asks_its_flags_overlay_of_its_struck_one_unless_another_is_asked() {
    use crate::skins::{Asked, Overlay};
    let combat = fighter(200.0, 10.0, 0.0);
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let blow = |flags, asked: Option<Asked>| {
        let mut app = resolving();
        let world = app.world_mut();
        let hero = world
            .spawn((
                combat,
                health,
                GlobalTransform::default(),
                Holding(opensacred_rules::fight::Holds {
                    sets: opensacred_rules::set_bonuses::Stats {
                        flags,
                        factor: 1.0,
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            ))
            .id();
        let target = world
            .spawn((combat, health, GlobalTransform::default()))
            .id();
        if let Some(asked) = asked {
            world.entity_mut(target).insert(asked);
        }
        world.write_message(Hit {
            attacker: hero,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([100.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
        app.update();
        app.world()
            .get::<Asked>(target)
            .map(|&Asked(overlay, seconds)| (overlay, seconds))
    };
    let split = |texture| Some((Overlay::Split(texture), 0.3));
    // The first bit held names it: 0x2's blue cells, 0x400's the stone skin's glow.
    assert_eq!(blow(0x2, None), split("FX_MULTITEXBASE02"));
    assert_eq!(blow(0x400 | 0x100, None), split("FX_NOISE"));
    assert_eq!(blow(0x400, None), split("FX_MULTITEXGLOW01"));
    // No flag, no split and no look; a skin asked this frame stands.
    assert_eq!(blow(0, None), None);
    assert_eq!(
        blow(0x2, Some(Asked(Overlay::Glow, 5.0))),
        Some((Overlay::Glow, 5.0))
    );
}

/// A creature's arms wearing one item of the effect `effect` of the value `value`, against any
/// opponent.
fn wearing_effect(effect: u32, value: i16) -> crate::npcs::Arms {
    let mut bonuses = [opensacred_rules::fight::Bonus::default(); opensacred_rules::fight::BONUSES];
    bonuses[0] = opensacred_rules::fight::Bonus {
        condition: 0,
        effect,
        value,
    };
    crate::npcs::Arms::wearing_values(ItemValues {
        bonuses,
        ..ItemValues::default()
    })
}

#[test]
fn a_creatures_items_give_its_strikes_their_critical_hit() {
    // docs/re/fight.md, "The rare effects": the getter sums any creature's items' slots, so that
    // a creature's item of 859 makes its blows critical, ×1.5 to ×2.5, where the same creature
    // without it strikes plain ones.
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[20.0, 30.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let lost = |arms: Option<crate::npcs::Arms>| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Hit>()
            .add_message::<Kill>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::PileFromHit>()
            .add_message::<crate::sfx::Play>()
            .insert_resource(Dice(Rng::of(0, 0, 0)))
            .init_resource::<Experience>()
            .init_resource::<Rules>()
            .add_systems(Update, resolve);
        let world = app.world_mut();
        let mut champion = world.spawn((combat, GlobalTransform::default()));
        if let Some(arms) = arms {
            champion.insert(arms);
        }
        let champion = champion.id();
        let hero = world
            .spawn((combat, health, GlobalTransform::default(), Body::standing()))
            .id();
        // Ten blows, the critical hit's chance 90 at each.
        for _ in 0..10 {
            app.world_mut().write_message(Hit {
                attacker: champion,
                target: hero,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some([20.0, 0.0, 0.0, 0.0]),
                kind: Kind::Plain,
                word: Word::None,
                ward: false,
                object: false,
                weapon: None,
            });
            app.update();
        }
        health.current - app.world().get::<Health>(hero).unwrap().current
    };
    let plain = lost(None);
    let critical = lost(Some(wearing_effect(
        opensacred_rules::fight::CRITICAL,
        1_000,
    )));
    assert!(plain > 0, "{plain}");
    // Each critical hit takes at least half a blow more.
    assert!(
        critical >= plain + plain / 10 / 2,
        "{critical} against {plain}"
    );
}

#[test]
fn a_creatures_items_lay_the_undead_it_kills_to_rest() {
    // docs/re/fight.md, "The undead that rise again": the killer's effect 863, a creature's too,
    // called with a null opponent (`0x570ED0(863, 0)`) so opponent-classed 863 slots count too.
    let arms = wearing_effect(opensacred_rules::undead::EXORCISM, 50);
    assert!((exorcist(1, None, Some(&arms), [0.0; 6]) - 50.0).abs() < 1e-3);
    assert!(exorcist(1, None, None, [0.0; 6]).abs() < f32::EPSILON);
    let unarmed = wearing_effect(opensacred_rules::fight::CRITICAL, 50);
    assert!(exorcist(1, None, Some(&unarmed), [0.0; 6]).abs() < f32::EPSILON);

    // Opponent-classed 863 (class 5 Undead) counts when holder is marked (`0x532D39`).
    let mut values = opensacred_rules::fight::ItemValues::default();
    values.bonuses[0] = opensacred_rules::fight::Bonus {
        condition: 5,
        effect: opensacred_rules::undead::EXORCISM,
        value: 40,
    };
    values.bonuses[1] = opensacred_rules::fight::Bonus {
        condition: 0,
        effect: opensacred_rules::fight::LUCK,
        value: 1,
    };
    let holding = Holding(opensacred_rules::fight::Holds {
        items: vec![values],
        ..Default::default()
    });
    assert!((exorcist(1, Some(&holding), None, [0.0; 6]) - 40.0).abs() < 1e-3);
}

#[test]
fn an_objects_hit_plays_no_sound_at_its_target_and_calls_no_line() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[20.0, 30.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let health = Health {
        current: 1_000_000,
        most: 1_000_000,
        level: 1,
    };
    let heard = |object: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Hit>()
            .add_message::<Kill>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::PileFromHit>()
            .add_message::<crate::sfx::Play>()
            .insert_resource(Dice(Rng::of(0, 0, 0)))
            .init_resource::<Experience>()
            .init_resource::<Rules>()
            .add_systems(Update, resolve);
        let world = app.world_mut();
        let caster = world.spawn((combat, GlobalTransform::default())).id();
        let target = world
            .spawn((combat, health, GlobalTransform::default()))
            .id();
        world.write_message(Hit {
            attacker: caster,
            target,
            share: 1.0,
            ranged: true,
            art: None,
            fixed: Some([40.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object,
            weapon: None,
        });
        app.update();
        let world = app.world();
        (
            world.resource::<Messages<crate::sfx::Blow>>().len(),
            world.resource::<Messages<crate::voices::Speak>>().len(),
        )
    };
    assert_eq!(heard(false), (1, 1));
    assert_eq!(heard(true), (0, 0));
}

/// The attacker's health and the health that the struck one lost after one sure strike of
/// 100 by a hero holding an item of the effect `effect` of the value `value`.
fn after_a_strike_with(effect: u32, value: i16) -> (u32, u32) {
    after_a_hit_with(effect, value, false)
}

/// The attacker's health and what the struck one lost after a hit of 100 fixed damage, a
/// poison's own strike where `poison`, by an attacker of an item of the effect `effect` of
/// the value `value`.
fn after_a_hit_with(effect: u32, value: i16, poison: bool) -> (u32, u32) {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut item = opensacred_rules::fight::ItemValues::default();
    item.bonuses[0] = opensacred_rules::fight::Bonus {
        condition: 0,
        effect,
        value,
    };
    let holding = Holding(opensacred_rules::fight::Holds {
        items: vec![item],
        ..Default::default()
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = |current| Health {
        current,
        most: 1_000,
        level: 1,
    };
    let hero = world
        .spawn((combat, health(50), holding, GlobalTransform::default()))
        .id();
    let target = world
        .spawn((combat, health(1_000), GlobalTransform::default()))
        .id();
    world.write_message(Hit {
        attacker: hero,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([100.0, 0.0, 0.0, 0.0]),
        kind: Kind::Plain,
        word: if poison { Word::Tick } else { Word::None },
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    let current = |entity| app.world().get::<Health>(entity).unwrap().current;
    (current(hero), 1_000 - current(target))
}

/// What a creature `distance` off lost to a hit of 100 fixed damage of an attacker of a weapon of
/// the family `family` in its right hand, making the art `art`, a shot where `ranged`.
fn lost_to_a_gun(family: u8, distance: f32, art: Option<u16>, ranged: bool) -> u32 {
    let mut app = resolving();
    let world = app.world_mut();
    let holding = Holding(Holds {
        weapon: true,
        gun: true,
        hands: [
            None,
            Some(ItemValues {
                family,
                ..ItemValues::default()
            }),
        ],
        ..Holds::default()
    });
    let target = world
        .spawn((
            fighter(10.0, 10.0, 0.0),
            Health {
                current: 1_000,
                most: 1_000,
                level: 1,
            },
            GlobalTransform::from_translation(Vec3::new(distance * 0.6, 3.0, distance * 0.8)),
        ))
        .id();
    let mut attacker = world.spawn((
        fighter(200.0, 10.0, 0.0),
        holding,
        GlobalTransform::default(),
    ));
    if let Some(art) = art {
        attacker.insert(crate::making::Making {
            art,
            target,
            point: None,
            level: None,
        });
    }
    let attacker = attacker.id();
    world.write_message(Hit {
        ranged,
        kind: if art.is_some() {
            Kind::Art
        } else {
            Kind::Plain
        },
        ..hit_of(attacker, target, Some([100.0, 0.0, 0.0, 0.0]))
    });
    app.update();
    1_000 - app.world().get::<Health>(target).unwrap().current
}

#[test]
fn a_guns_shot_falls_off_beyond_its_range() {
    use opensacred_rules::fight::{MUSKETS_FAMILY, PISTOLS_FAMILY};
    // docs/re/fight.md, "A strike's resolution": the musket whole within 450, 450/787.5 of
    // its sum at 675; the pistol 300/1,050 there, on the distance along the ground.
    assert_eq!(lost_to_a_gun(MUSKETS_FAMILY, 143.0, None, true), 100);
    assert_eq!(lost_to_a_gun(MUSKETS_FAMILY, 675.0, None, true), 57);
    assert_eq!(lost_to_a_gun(PISTOLS_FAMILY, 675.0, None, true), 29);
    // The Dwarf's `Attacke` and `Rundum` with it fall off too, a kick does not.
    assert_eq!(lost_to_a_gun(MUSKETS_FAMILY, 675.0, Some(1080), false), 57);
    assert_eq!(lost_to_a_gun(MUSKETS_FAMILY, 675.0, Some(1078), false), 57);
    assert_eq!(lost_to_a_gun(MUSKETS_FAMILY, 675.0, Some(1093), false), 100);
    // A strike of no shot, or with a weapon of another family, strikes whole.
    assert_eq!(lost_to_a_gun(MUSKETS_FAMILY, 675.0, None, false), 100);
    assert_eq!(lost_to_a_gun(0, 675.0, None, true), 100);
}

/// What a creature lost to the hero's sure hit of 100 fixed damage, two hours into the game,
/// a hurled item's where `hurled`.
fn lost_two_hours_in(hurled: bool) -> u32 {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .insert_resource(crate::drops::Survival::of(7_200.0))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let hero = world
        .spawn((combat, health, Body::standing(), GlobalTransform::default()))
        .id();
    let target = world
        .spawn((combat, health, GlobalTransform::default()))
        .id();
    world.write_message(Hit {
        attacker: hero,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: (!hurled).then_some([100.0, 0.0, 0.0, 0.0]),
        kind: if hurled {
            Kind::Hurled([100.0, 0.0, 0.0, 0.0])
        } else {
            Kind::Plain
        },
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    1_000 - app.world().get::<Health>(target).unwrap().current
}

#[test]
fn a_hurled_items_damages_take_no_survivals_raise() {
    // The hero's fixed damages rise by the survival's share of its counter (`0x56C156`);
    // a hurled item's take the attack record's place and none (`0x56BC81`, #3382).
    let raised = lost_two_hours_in(false);
    let hurled = lost_two_hours_in(true);
    assert_eq!(hurled, 100);
    assert!(raised > hurled, "{raised} {hurled}");
}

#[test]
fn a_followers_kill_gives_its_experience_to_the_hero_and_none_to_the_follower() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = |current| Health {
        current,
        most: 1_000,
        level: 5,
    };
    let hero = world
        .spawn((
            combat,
            health(500),
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let follower = world
        .spawn((
            combat,
            health(500),
            crate::followers::Follower::of(hero),
            GlobalTransform::default(),
        ))
        .id();
    let victim = world
        .spawn((
            combat,
            health(10),
            Worth([100, 0]),
            GlobalTransform::default(),
        ))
        .id();
    let before = world.resource::<Experience>().points;
    world.write_message(Hit {
        attacker: follower,
        target: victim,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([100.0, 0.0, 0.0, 0.0]),
        kind: Kind::Plain,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    assert_eq!(app.world().get::<Health>(victim).unwrap().current, 0);
    assert!(app.world().resource::<Experience>().points > before);
    // Its kill is told, for a raised dead's raising to chain on it, but earns it nothing
    // (#4354).
    let kills: Vec<Kill> = app
        .world_mut()
        .resource_mut::<Messages<Kill>>()
        .drain()
        .collect();
    assert_eq!(kills.len(), 1);
    assert!(kills[0].killer == follower && kills[0].victim == victim && !kills[0].earns);
}

#[test]
fn a_sudden_death_kills_of_no_strike_and_takes_the_body_of_no_dialogue_away() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<SuddenDeath>()
        .add_message::<Kill>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, (die_suddenly, vanish).chain());
    let world = app.world_mut();
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 5,
    };
    let hero = world.spawn(Body::standing()).id();
    let plain = world.spawn((health, Worth([100, 0]))).id();
    let talker = world
        .spawn((health, Worth([100, 0]), crate::npcs::Talk("one".into())))
        .id();
    let immortal = world.spawn((health, Worth([100, 0]), Immortal)).id();
    let risen = world.spawn((health, Worth([100, 0]))).id();
    // The effect 54's bit spares a quest's creature (`0x52F3C3`).
    let quests = world
        .spawn((health, Worth([100, 0]), QuestWeapon("17684".into())))
        .id();
    for target in [plain, talker, immortal, risen, quests] {
        world.write_message(SuddenDeath {
            killer: Some(hero),
            target,
        });
    }
    app.update();
    let world = app.world();
    let current = |entity| world.get::<Health>(entity).unwrap().current;
    assert_eq!((current(plain), current(talker)), (0, 0));
    assert_eq!(current(immortal), health.current);
    assert!(world.get::<Dies>(immortal).is_none());
    assert_eq!(current(quests), health.current);
    assert!(world.get::<Dies>(quests).is_none());
    // Of no strike, so of no blood, line, drop or region's count, and its experience the
    // hero's as a strike's kill gives it.
    let dies = world.get::<Dies>(plain).unwrap();
    assert!(dies.sudden && dies.vanishes && dies.killed && !dies.by_creature);
    let dies = world.get::<Dies>(talker).unwrap();
    assert!(dies.sudden && !dies.vanishes && dies.killed);
    assert!(world.resource::<Experience>().points > 0);
    assert!(world.resource::<Messages<Kill>>().is_empty());
    // The one of no dialogue is hidden at once and destroyed some frames on; the one of a
    // dialogue lies.
    assert_eq!(world.get::<Visibility>(plain), Some(&Visibility::Hidden));
    assert!(world.get::<Visibility>(talker).is_none());
    assert!(world.get::<crate::undead::Destroyed>(plain).is_none());
    // One that its death's function gives health back stands again, seen.
    app.world_mut().entity_mut(risen).remove::<Dies>();
    for _ in 0..VANISHES_AFTER {
        app.update();
    }
    let world = app.world();
    assert!(world.get::<crate::undead::Destroyed>(plain).is_some());
    assert!(world.get::<crate::undead::Destroyed>(talker).is_none());
    assert!(world.get::<crate::undead::Destroyed>(risen).is_none());
    assert_eq!(world.get::<Visibility>(risen), Some(&Visibility::Inherited));
}

#[test]
fn an_undead_rises_at_90_from_a_strike_of_the_kind_0_and_at_45_from_any_other() {
    // docs/re/fight.md, "The undead that rise again", "The roll": by the record's kind alone, so
    // a plain arrow, a gun's shot and a spell's object at 90, a bow art's arrow, a thrown item,
    // 1083's flier and set 58's kill at 45.
    let hit = |ranged: bool, art: bool, kind: Kind, object: bool| Hit {
        attacker: Entity::PLACEHOLDER,
        target: Entity::PLACEHOLDER,
        share: 1.0,
        ranged,
        art: art.then_some(1001),
        fixed: None,
        kind,
        word: Word::None,
        ward: false,
        object,
        weapon: None,
    };
    let chance = |hit: Hit| opensacred_rules::undead::chance(!hit.marks(), false);
    assert_eq!(chance(hit(false, false, Kind::Plain, false)), 90);
    assert_eq!(chance(hit(true, false, Kind::Plain, false)), 90);
    assert_eq!(chance(hit(true, false, Kind::Plain, true)), 90);
    assert_eq!(chance(hit(true, true, Kind::Plain, false)), 90);
    assert_eq!(chance(hit(true, true, Kind::Art, false)), 45);
    assert_eq!(chance(hit(false, true, Kind::Art, false)), 45);
    assert_eq!(chance(hit(false, false, Kind::Hurled([5.0; 4]), false)), 45);
    assert_eq!(chance(hit(false, false, Kind::Flung, false)), 45);
    assert_eq!(chance(hit(false, false, Kind::StruckDown, false)), 45);
}

#[test]
fn a_death_by_a_strike_of_a_kind_marks_the_struck_one() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = |current| Health {
        current,
        most: 1_000,
        level: 5,
    };
    let hero = world
        .spawn((
            combat,
            health(500),
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    // Two victims, one of them knocked down once before: the fixed strike kills both.
    let plain = world
        .spawn((combat, health(10), GlobalTransform::default()))
        .id();
    let marked = world
        .spawn((
            combat,
            health(10),
            KnockMarks::default().knocked(),
            GlobalTransform::default(),
        ))
        .id();
    for (target, marks) in [(plain, false), (marked, true)] {
        world.write_message(Hit {
            attacker: hero,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([100.0, 0.0, 0.0, 0.0]),
            kind: if marks { Kind::Art } else { Kind::Plain },
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
    app.update();
    let world = app.world();
    assert_eq!(world.get::<Health>(plain).unwrap().current, 0);
    assert!(world.get::<KnockMarks>(plain).is_none());
    // Its first knock-down's mark kept, the second added.
    assert_eq!(
        world.get::<KnockMarks>(marked),
        Some(&KnockMarks(KnockMarks::FIRST | KnockMarks::SECOND))
    );
}

#[test]
fn a_creature_that_kills_a_raised_one_earns_nothing_and_tells_its_kill() {
    // docs/re/fight.md, "Who is sent the experience": a raised victim is worth 0 to any killer,
    // its event still sent.
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let kill = |raised: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Hit>()
            .add_message::<Kill>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::PileFromHit>()
            .add_message::<crate::sfx::Play>()
            .insert_resource(Dice(Rng::of(0, 0, 0)))
            .init_resource::<Experience>()
            .init_resource::<crate::statistics::Tally>()
            .init_resource::<Rules>()
            .add_systems(Update, resolve);
        let world = app.world_mut();
        let health = |current| Health {
            current,
            most: 1_000,
            level: 1,
        };
        let killer = world
            .spawn((combat, health(500), GlobalTransform::default()))
            .id();
        let mut mind = crate::ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        );
        if raised {
            mind.flags |= opensacred_rules::casts::RAISED;
        }
        let victim = world
            .spawn((
                combat,
                health(10),
                Worth([100, 10]),
                mind,
                GlobalTransform::default(),
            ))
            .id();
        world.write_message(Hit {
            attacker: killer,
            target: victim,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([100.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
        app.update();
        let world = app.world_mut();
        assert_eq!(world.get::<Health>(victim).unwrap().current, 0);
        let kills: Vec<Kill> = world.resource_mut::<Messages<Kill>>().drain().collect();
        assert_eq!(kills.len(), 1);
        assert!(kills[0].killer == killer && kills[0].victim == victim);
        kills[0]
    };
    let raised = kill(true);
    assert!(!raised.earns && raised.worth == Worth([0, 0]));
    let common = kill(false);
    assert!(common.earns && common.worth == Worth([100, 10]));
}

#[test]
fn a_trample_kill_is_the_horses_whose_creatures_kill_drops_and_records_nothing() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<crate::statistics::Tally>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = |current, level| Health {
        current,
        most: 1_000,
        level,
    };
    let hero = world
        .spawn((
            combat,
            health(500, 1),
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let horse = world
        .spawn((
            combat,
            health(500, 30),
            crate::riding::Ridden::by(hero, None),
            GlobalTransform::default(),
        ))
        .id();
    let victim = world
        .spawn((
            combat,
            health(10, 1),
            Worth([100, 10]),
            GlobalTransform::default(),
        ))
        .id();
    let before = world.resource::<Experience>().points;
    // The trample's strike, the horse's (`0x597B3C`).
    world.write_message(Hit {
        attacker: horse,
        target: victim,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([100.0, 0.0, 0.0, 0.0]),
        kind: Kind::Plain,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Health>(victim).unwrap().current, 0);
    // A creature's kill: the horse earns it through `npcs::earn`, the hero nothing here; it
    // drops nothing and counts in no statistics.
    assert_eq!(world.resource::<Experience>().points, before);
    let dies = world.get::<Dies>(victim).unwrap();
    assert!(dies.by_creature && !dies.by_follower);
    assert_eq!(world.resource::<crate::statistics::Tally>().kills, 0);
    let kills: Vec<Kill> = world.resource_mut::<Messages<Kill>>().drain().collect();
    assert_eq!(kills.len(), 1);
    assert!(kills[0].killer == horse && kills[0].victim == victim && kills[0].earns);
    assert_eq!((kills[0].worth, kills[0].level), (Worth([100, 10]), 1));
}

/// What a creature of a poison's resistance of 50 lost to a strike of 8 poison, a poison's own
/// strike where `poison`.
fn lost_to_eight_poison(poison: bool) -> u32 {
    let combat = |resistance| {
        Combat(opensacred_rules::fight::Combat {
            attack: 200.0,
            defence: 10.0,
            damage: [[0.0; 2]; 4],
            resistance,
            damping: [0; 4],
            speed: 140.0,
            pace: 130.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: opensacred_rules::fight::CAST_SPEED,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 200.0,
            defence_base: 10.0,
        })
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let poisoner = world
        .spawn((combat([0.0; 4]), health, GlobalTransform::default()))
        .id();
    let target = world
        .spawn((
            combat([0.0, 0.0, 0.0, 50.0]),
            health,
            GlobalTransform::default(),
        ))
        .id();
    world.write_message(Hit {
        attacker: poisoner,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([0.0, 0.0, 0.0, 8.0]),
        kind: Kind::Plain,
        word: if poison { Word::Tick } else { Word::None },
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    1_000 - app.world().get::<Health>(target).unwrap().current
}

#[test]
fn a_poisons_own_strike_meets_no_resistance() {
    // No record of the struck one: its 8 whole (`0x56B6AA`, #3482); a strike of fixed poison
    // that is no poison's own meets the resistance of 50.
    assert_eq!(lost_to_eight_poison(true), 8);
    assert!(lost_to_eight_poison(false) < 8);
}

/// What a goblin warrior lost to the hero's sure strike of 20 to 20 physical, the hero holding
/// an item of an 801 of 10 against the side `side`.
fn lost_to_a_slot_against(side: u8) -> u32 {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[20.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut item = opensacred_rules::fight::ItemValues::default();
    item.bonuses[0] = opensacred_rules::fight::Bonus {
        condition: u16::from(side),
        effect: 801,
        value: 10,
    };
    let holding = Holding(opensacred_rules::fight::Holds {
        items: vec![item],
        ..Default::default()
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let hero = world
        .spawn((
            combat,
            health,
            holding,
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let mind = crate::ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 180.0],
        (76, 8),
    );
    assert_eq!(mind.side, 8);
    let goblin = world
        .spawn((combat, health, mind, GlobalTransform::default()))
        .id();
    world.write_message(Hit {
        attacker: hero,
        target: goblin,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: Kind::Plain,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    1_000 - app.world().get::<Health>(goblin).unwrap().current
}

#[test]
fn the_heros_slot_against_a_class_raises_its_strike_at_one_of_it() {
    // 20 against the side 8 is 30 (#3417); against another side, 20.
    let of_it = lost_to_a_slot_against(8);
    let other = lost_to_a_slot_against(5);
    assert_eq!(other, 20);
    assert!(of_it > other, "{of_it} {other}");
}

#[test]
fn a_poisons_strike_pays_for_its_poisoners_842_and_leeches_nothing() {
    // As the original's, every strike of the poison that the wearer's weapon left reaches
    // 842's block (seen, #3081, #3373), and none its 841 (`0x5708D3`).
    let (paid, _) = after_a_hit_with(opensacred_rules::fight::PAINKILLER, 20, true);
    assert!((1..40).contains(&paid), "{paid}");
    let (leeched, _) = after_a_hit_with(opensacred_rules::fight::LEECH, 50, true);
    assert_eq!(leeched, 50);
}

#[test]
fn a_strike_pays_for_its_842_and_leeches_by_its_841() {
    // Half its damage taken back at a distance of 0; a fifth of it paid, less 1, which the
    // struck one does not lose, its health fallen before the raise.
    let (plain, lost) = after_a_strike_with(opensacred_rules::fight::CRITICAL, 0);
    assert_eq!(plain, 50);
    let (leeched, _) = after_a_strike_with(opensacred_rules::fight::LEECH, 50);
    assert!(leeched > 80, "{leeched}");
    let (paid, lost_too) = after_a_strike_with(opensacred_rules::fight::PAINKILLER, 20);
    assert!((1..40).contains(&paid), "{paid}");
    assert_eq!(lost_too, lost);
}

#[test]
fn a_gift_of_a_spells_object_is_turned_aside_as_its_strike_would_be() {
    // The fear's effect at a creature of no magic defence comes always; at one of a great
    // magic defence, as a strike, mostly not (#3078).
    let mut dice = Dice(crate::seed::dice(0));
    let (target, caster) = (Entity::from_raw_u32(1).expect("an id"), Entity::PLACEHOLDER);
    let turned = |dice: &mut Dice, ward: f32| {
        (0..100)
            .filter(|_| turned_aside(dice, (ward, 10, 0.0), None, (target, caster)).is_some())
            .count()
    };
    assert_eq!(turned(&mut dice, 0.0), 0);
    let warded = turned(&mut dice, 1_000.0);
    assert!(warded > 80, "{warded}");
    assert_eq!(
        turned_aside(
            &mut Dice(crate::seed::dice(0)),
            (1e9, 1, 0.0),
            None,
            (target, caster)
        ),
        Some(Turned::Defence)
    );
}

/// The hero's health after ten spell strikes of 100 at it by a creature of level 1, each
/// asking its magic defence where `ward`, the hero's items' 858 of `value`.
fn after_ten_spells(ward: bool, value: i16) -> u32 {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let mut item = opensacred_rules::fight::ItemValues::default();
    item.bonuses[0] = opensacred_rules::fight::Bonus {
        condition: 0,
        effect: opensacred_rules::fight::MAGIC_DEFENCE,
        value,
    };
    let holding = Holding(opensacred_rules::fight::Holds {
        items: vec![item],
        ..Default::default()
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    let world = app.world_mut();
    let health = Health {
        current: 1_000,
        most: 1_000,
        level: 1,
    };
    let hero = world
        .spawn((
            combat,
            health,
            holding,
            crate::hero::Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let caster = world
        .spawn((combat, health, GlobalTransform::default()))
        .id();
    for _ in 0..10 {
        world.write_message(Hit {
            attacker: caster,
            target: hero,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([100.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward,
            object: false,
            weapon: None,
        });
    }
    app.update();
    app.world().get::<Health>(hero).unwrap().current
}

#[test]
fn the_heros_terror_fells_the_weak_hostiles_at_its_look() {
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 10.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10.0,
        defence_base: 10.0,
    });
    let mut item = opensacred_rules::fight::ItemValues::default();
    item.bonuses[0] = opensacred_rules::fight::Bonus {
        condition: 0,
        effect: opensacred_rules::fight::TERROR,
        value: 10,
    };
    let holding = Holding(opensacred_rules::fight::Holds {
        items: vec![item],
        ..Default::default()
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // Dice by which a strike's death would raise the skeleton below.
        .insert_resource(Dice(Rng::of(1, 2, 3)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .init_resource::<crate::crowd::Nearest>()
        .add_systems(Update, terrify);
    app.world_mut().resource_mut::<Experience>().level = 20;
    let world = app.world_mut();
    world.spawn((
        Transform::default(),
        crate::hero::Body::standing(),
        combat,
        holding,
    ));
    // A goblin of level 7 and one of level 8, 300 off: the hero of level 20 with 10 of the
    // terror on bronze fells those of a level up to 7 (`Rules::terror_threshold`).
    let goblin = |world: &mut World, level, kind| {
        let mind = crate::ai::Mind::new(
            Vec3::ZERO,
            opensacred_rules::ways::HOSTILE,
            (false, false),
            None,
            [70.0, 180.0],
            (kind, 1),
        );
        let health = Health {
            current: 50,
            most: 50,
            level,
        };
        world
            .spawn((Transform::from_xyz(300.0, 0.0, 0.0), health, mind, combat))
            .id()
    };
    let weak = goblin(world, 7, 76);
    let strong = goblin(world, 8, 76);
    // A magic skeleton that it fells dies its last death: the terror sets its most health 0,
    // where a strike's death rolls its rise (`+0x4D4`; docs/re/fight.md, "The terror (852)", #4395).
    let skeleton = goblin(world, 7, 48);
    let mut nearest = world.resource_mut::<crate::crowd::Nearest>();
    nearest.looked = true;
    nearest.hostiles = vec![weak, strong, skeleton];
    app.update();
    let fell = |entity| app.world().get::<Dies>(entity).is_some();
    assert!(fell(weak) && !fell(strong));
    assert_eq!(app.world().get::<Health>(weak).unwrap().current, 0);
    assert!(fell(skeleton));
    assert!(!app.world().get::<Dies>(skeleton).unwrap().rises);
    assert!(app.world().get::<crate::undead::Rises>(skeleton).is_none());
}

#[test]
fn the_magic_defence_turns_a_spells_strike_aside_whole() {
    // Ten strikes that ask none land, and so do those at a hero without the effect.
    let plain = after_ten_spells(false, 1_000);
    assert!(plain < 1_000);
    assert_eq!(after_ten_spells(true, 0), plain);
    // 858 of 1000 against a caster of level 1: 99 rolls of 100 turn one aside, at most a
    // strike or two landing.
    let lost = (1_000 - plain) / 10;
    assert!(after_ten_spells(true, 1_000) >= 1_000 - 2 * lost);
}

#[test]
fn a_number_rises_25_pixels_a_second_and_fades_evenly_from_its_start() {
    assert_eq!(shown(NUMBER_SHOWS), (0.0, 1.0));
    // A line's 3 s: a third of its strength left 2 s on, 50 pixels risen.
    let (risen, strength) = shown(NUMBER_SHOWS - 2.0);
    assert!((risen - 50.0).abs() < 1e-3);
    assert!((strength - 1.0 / 3.0).abs() < 1e-6);
    assert_eq!(NUMBER_SHOWS, crate::lines::SHOWS);
    assert_eq!(shown(0.0).1, 0.0);
}

#[test]
fn a_number_rises_and_fades_on_the_real_time_while_the_world_is_paused() {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_systems(Update, age);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    let label = app.world_mut().spawn_empty().id();
    let number = app
        .world_mut()
        .spawn(Number {
            at: Vec3::ZERO,
            left: NUMBER_SHOWS,
            text: "7".into(),
            color: NUMBER_COLOR,
            label: Some(label),
        })
        .id();
    app.update();
    let left = |app: &App| app.world().get::<Number>(number).map(|number| number.left);
    let first = left(&app).unwrap();
    for _ in 0..10 {
        app.update();
    }
    // A second of the real time taken in the pause, the world's none.
    assert!((first - left(&app).unwrap() - 1.0).abs() < 1e-3);
    assert_eq!(app.world().resource::<Time<Virtual>>().elapsed_secs(), 0.0);
    for _ in 0..30 {
        app.update();
    }
    // Its time out, it and its label are gone.
    assert_eq!(left(&app), None);
    assert!(app.world().get_entity(label).is_err());
}

#[test]
fn a_number_starts_120_pixels_over_its_struck_one_at_the_zoom_1() {
    let at = Vec3::new(10.0, 5.0, 20.0);
    let start = number_start(at);
    assert_eq!((start.x, start.z), (at.x, at.z));
    assert!((crate::iso::pixels_of(start.y - at.y) - 120.0).abs() < 1e-3);
}

#[test]
fn a_number_is_yellow_red_over_the_hero_and_magenta_over_its_follower() {
    // `0x5325BD`'s colours (#4388).
    assert_eq!(number_color(false, false), Color::srgb(1.0, 1.0, 0.0));
    assert_eq!(number_color(true, false), Color::srgb(1.0, 0.0, 0.0));
    assert_eq!(number_color(false, true), Color::srgb(1.0, 0.0, 1.0));
}

#[test]
fn a_numbers_box_stands_centred_20_pixels_right_of_its_place_at_the_zoom_1() {
    // A box 40 wide at 100,200, risen 10 (#4388): from 100 + 20 − 20 across, 190 down.
    let size = Vec2::new(40.0, 13.0);
    assert_eq!(
        number_corner(Vec2::new(100.0, 200.0), size, (10.0, 1.0)),
        Vec2::new(100.0, 190.0)
    );
    // The zoom 2, the widest view, halves the 20; its rise it leaves.
    assert_eq!(
        number_corner(Vec2::new(100.0, 200.0), size, (10.0, 2.0)),
        Vec2::new(90.0, 190.0)
    );
}

#[test]
fn two_numbers_at_one_place_stand_one_over_the_other() {
    // " 30 " twice at one place, as the original laid them (#4240): the second 14 up.
    let size = Vec2::new(29.0, NUMBER_CAP) + 2.0;
    let corner = Vec2::new(346.0, 264.0);
    let laid = crate::labels::lay_out_in(&[0, 1], &[corner; 2], &[size; 2]);
    assert_eq!(laid[0].map(|rect| rect.min), Some(corner));
    assert_eq!(laid[1].map(|rect| rect.min), Some(corner - Vec2::Y * 14.0));
}

#[test]
fn each_kind_of_record_asks_its_own_roll_and_its_own_mark() {
    let hit = |fixed, kind, art| Hit {
        attacker: Entity::PLACEHOLDER,
        target: Entity::PLACEHOLDER,
        share: 1.0,
        ranged: false,
        art,
        fixed,
        kind,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    };
    // Fixed damages land without a roll, whatever the kind (`0x56B939`); four that come to 0
    // leave the attacker's own strike (`0x56B1B9`).
    let fixed = hit(Some([10.0, 0.0, 0.0, 0.0]), Kind::Art, Some(3));
    assert_eq!(fixed.landing(), Landing::Sure);
    let none = hit(Some([0.4, 0.0, 0.0, 0.0]), Kind::Plain, None);
    assert_eq!(
        (none.fixed_damages(), none.landing()),
        (None, Landing::Plain)
    );
    // The kind 0 takes the plain roll, an art in play or not (`0x56C0C7`), and marks nothing.
    let plain = hit(None, Kind::Plain, Some(3));
    assert_eq!(plain.landing(), Landing::Plain);
    assert!(!plain.marks() && plain.hurled().is_none());
    // Any other the arts' roll where an art is in play, else none (`0x56BF84`), and its death
    // marks the struck one (`0x532AF5`).
    for kind in [
        Kind::Art,
        Kind::Flung,
        Kind::Hurled([5.0, 0.0, 0.0, 0.0]),
        Kind::StruckDown,
    ] {
        assert_eq!(
            hit(None, kind, Some(3)).landing(),
            Landing::Art(3),
            "{kind:?}"
        );
        assert_eq!(hit(None, kind, None).landing(), Landing::Sure, "{kind:?}");
        assert!(hit(None, kind, None).marks(), "{kind:?}");
    }
    // The kind 3 alone carries its item's damages in place of the rolled ones (`0x56BC81`).
    let hurled = hit(None, Kind::Hurled([5.0, 0.0, 0.0, 0.0]), None);
    assert_eq!(hurled.hurled(), Some([5.0, 0.0, 0.0, 0.0]));
    assert_eq!(hit(None, Kind::Art, None).hurled(), None);
    // The second word 17 alone is an effect's tick.
    let tick = Hit {
        word: Word::Tick,
        ..plain
    };
    assert!(tick.ticks() && !plain.ticks());
    let struck_down = Hit {
        word: Word::StruckDown,
        ..plain
    };
    assert!(!struck_down.ticks());
}

/// The values of a fighter of the attack `attack`, the defence `defence` and the physical damage
/// `damage` to `damage`.
fn fighter(attack: f32, defence: f32, damage: f32) -> Combat {
    Combat(opensacred_rules::fight::Combat {
        attack,
        defence,
        damage: [[damage, damage], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 0.0,
        defence_base: 0.0,
    })
}

/// The app of [`resolve`] with the messages and the resources it reads.
fn resolving() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Hit>()
        .add_message::<Kill>()
        .add_message::<Struck>()
        .add_message::<SetBlow>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::remarks::Remark>()
        .add_message::<crate::drops::PileFromHit>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Dice(Rng::of(0, 0, 0)))
        .init_resource::<Experience>()
        .init_resource::<Rules>()
        .add_systems(Update, resolve);
    app
}

/// An item of the bonus `effect` of the value `value` and the condition `condition`.
fn item_of((condition, effect, value): (u16, u32, i16)) -> ItemValues {
    let mut item = ItemValues::default();
    item.bonuses[0] = opensacred_rules::fight::Bonus {
        condition,
        effect,
        value,
    };
    item
}

/// Spawns `count` creatures of the side `side`, each of 1,000 health, in `world`.
fn creatures_of(world: &mut World, side: u8, count: usize) -> Vec<Entity> {
    (0..count)
        .map(|_| {
            let mut mind = crate::ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [70.0, 180.0],
                (76, side),
            );
            mind.side = side;
            world
                .spawn((
                    fighter(200.0, 10.0, 20.0),
                    Health {
                        current: 1_000,
                        most: 1_000,
                        level: 1,
                    },
                    mind,
                    GlobalTransform::default(),
                ))
                .id()
        })
        .collect()
}

/// A hit of `attacker` at `target`, of the fixed damages `fixed` where some.
fn hit_of(attacker: Entity, target: Entity, fixed: Option<[f32; 4]>) -> Hit {
    Hit {
        attacker,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed,
        kind: Kind::Plain,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    }
}

/// The health that 20 of the hero's strikes leave of a creature of the quest's weapon `only`
/// where some, the hero holding a weapon of the script name `name` in its right hand where
/// some, each hit made over by `shaped`.
fn left_by_strikes(only: Option<&str>, name: Option<&str>, shaped: impl Fn(Hit) -> Hit) -> u32 {
    let mut app = resolving();
    let mut sets = crate::sets::WeaponSets::default();
    sets.halves[0][1] = Some(opensacred_rules::drops::Dropped {
        kind: opensacred_rules::drops::Kind::Weapon,
        item: 7919,
        level: 1,
        key: 0,
        quality: 0,
        amount: 1,
        values: None,
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: name.map(str::to_owned),
    });
    app.insert_resource(sets);
    let world = app.world_mut();
    let holding = Holding(Holds {
        weapon: true,
        ..Holds::default()
    });
    let hero = world
        .spawn((
            fighter(400.0, 10.0, 20.0),
            holding,
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let target = creatures_of(world, 8, 1)[0];
    if let Some(only) = only {
        world
            .entity_mut(target)
            .insert(QuestWeapon(only.to_owned()));
    }
    for _ in 0..20 {
        world.write_message(shaped(hit_of(hero, target, None)));
    }
    app.update();
    app.world().get::<Health>(target).unwrap().current
}

#[test]
fn a_quests_creature_takes_the_strikes_of_its_weapon_alone() {
    // docs/re/fight.md, "A strike's resolution": the effect 54 of `CreateNPC`'s tag `0x9D`
    // drops each strike whose record names another weapon, as a miss.
    let plain = |hit| hit;
    assert!(left_by_strikes(None, None, plain) < 1_000);
    assert!(left_by_strikes(Some("17684"), Some("17684"), plain) < 1_000);
    assert_eq!(
        left_by_strikes(Some("17684"), Some("sam3_waffe"), plain),
        1_000
    );
    assert_eq!(left_by_strikes(Some("17684"), None, plain), 1_000);
    // A spell's object's strike names the object, not the weapon.
    let object = |hit| Hit {
        object: true,
        fixed: Some([20.0, 0.0, 0.0, 0.0]),
        ..hit
    };
    assert_eq!(left_by_strikes(Some("17684"), Some("17684"), object), 1_000);
}

/// How many of 40 creatures the hero's strike stunned, each struck once by the hero holding an
/// item of the stun 862 of 10,000, a weapon in its hand where `weapon`, its hit a plain strike's
/// made over by `shaped`: those that left their fight and stand held.
fn stunned_by(weapon: bool, shaped: impl Fn(Hit) -> Hit) -> usize {
    let mut app = resolving();
    let world = app.world_mut();
    let holding = Holding(Holds {
        weapon,
        items: vec![item_of((0, opensacred_rules::fight::STUN, 10_000))],
        ..Holds::default()
    });
    let hero = world
        .spawn((
            fighter(200.0, 10.0, 20.0),
            holding,
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let struck = creatures_of(world, 8, 40);
    for &target in &struck {
        world.write_message(shaped(hit_of(hero, target, None)));
    }
    app.update();
    struck
        .iter()
        .filter(|&&creature| {
            app.world()
                .get::<crate::ai::Mind>(creature)
                .is_some_and(|mind| mind.held())
        })
        .count()
}

#[test]
fn the_heros_strike_with_a_weapon_stuns_a_creature_by_its_862() {
    // docs/re/fight.md, "The rare effects", 862: weighed for a strike whose record carries a
    // weapon, a roll below its chance; holding, the creature stops what it does and is held.
    let plain = |hit| hit;
    let stunned = stunned_by(true, plain);
    assert!((10..40).contains(&stunned), "{stunned}");
    // A bow art's arrow carries the bow; a hurled weapon itself, the hand empty.
    let arrow = |hit| Hit {
        ranged: true,
        art: Some(1),
        kind: Kind::Art,
        ..hit
    };
    let stunned = stunned_by(true, arrow);
    assert!((10..40).contains(&stunned), "{stunned}");
    let hurled = |hit| Hit {
        kind: Kind::Hurled([20.0, 0.0, 0.0, 0.0]),
        ..hit
    };
    let stunned = stunned_by(false, hurled);
    assert!((10..40).contains(&stunned), "{stunned}");
    // Bare hands carry no weapon; a spell's object's strike names the object.
    assert_eq!(stunned_by(false, plain), 0);
    let object = |hit| Hit {
        object: true,
        fixed: Some([20.0, 0.0, 0.0, 0.0]),
        ..hit
    };
    assert_eq!(stunned_by(true, object), 0);
}

#[test]
fn a_hits_record_carries_a_weapon_but_a_flung_ones_an_objects_and_a_ticks() {
    let hit = hit_of(Entity::PLACEHOLDER, Entity::PLACEHOLDER, None);
    assert!(hit.carries_weapon(true) && !hit.carries_weapon(false));
    let art = Hit {
        kind: Kind::Art,
        ..hit
    };
    assert!(art.carries_weapon(true));
    let hurled = Hit {
        kind: Kind::Hurled([1.0, 0.0, 0.0, 0.0]),
        ..hit
    };
    assert!(hurled.carries_weapon(false));
    let flung = Hit {
        kind: Kind::Flung,
        ..hit
    };
    assert!(!flung.carries_weapon(true));
    let object = Hit {
        object: true,
        ..hit
    };
    assert!(!object.carries_weapon(true));
    let tick = Hit {
        word: Word::Tick,
        ..hit
    };
    assert!(!tick.carries_weapon(true));
    let fixed = Hit {
        fixed: Some([5.0, 0.0, 0.0, 0.0]),
        ..hit
    };
    assert!(!fixed.carries_weapon(true));
    // Fixed damages that come to 0 leave the attacker's own strike.
    let own = Hit {
        fixed: Some([0.0; 4]),
        ..hit
    };
    assert!(own.carries_weapon(true));
}

/// What each of 20 creatures of the side `side` lost to the hero's sure hit of 100, the hero at
/// 50 of its 1,000 health and holding `items`, and the creatures whose gold piles the hits made
/// fall, with each pile's most.
fn struck_rarely_items(
    items: Vec<opensacred_rules::fight::ItemValues>,
    side: u8,
) -> (Vec<u32>, Vec<(Entity, u32)>) {
    let mut app = resolving();
    let world = app.world_mut();
    let holding = Holding(Holds {
        weapon: true,
        items,
        ..Holds::default()
    });
    let hero = world
        .spawn((
            fighter(200.0, 10.0, 20.0),
            Health {
                current: 50,
                most: 1_000,
                level: 1,
            },
            holding,
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let struck = creatures_of(world, side, 20);
    for &target in &struck {
        world.write_message(hit_of(hero, target, Some([100.0, 0.0, 0.0, 0.0])));
    }
    app.update();
    let lost = struck
        .iter()
        .map(|&creature| 1_000 - app.world().get::<Health>(creature).unwrap().current)
        .collect();
    let piles = app
        .world_mut()
        .resource_mut::<Messages<crate::drops::PileFromHit>>()
        .drain()
        .map(|pile| (pile.creature, pile.most))
        .collect();
    (lost, piles)
}

/// [`struck_rarely_items`] with one item carrying `bonus`.
fn struck_rarely(bonus: (u16, u32, i16), side: u8) -> (Vec<u32>, Vec<(Entity, u32)>) {
    struck_rarely_items(vec![item_of(bonus)], side)
}

#[test]
fn the_heros_critical_hits_reach_the_creatures_of_its_slots_class() {
    // docs/re/fight.md, "The rare effects", 859: against the defender, a slot of a class of
    // opponents counted only against one of that side once the holder is marked (`0x57A5AC`);
    // holding, the whole damage times 1.5 to 2.5.
    let (plain, _) = struck_rarely((0, opensacred_rules::fight::CRITICAL, 0), 8);
    assert!(plain.iter().all(|&lost| lost == 100), "{plain:?}");
    let critical = |lost: &u32| (150..=250).contains(lost);
    let (any, _) = struck_rarely((0, opensacred_rules::fight::CRITICAL, 10_000), 8);
    assert!(
        any.iter().all(|lost| *lost == 100 || critical(lost)),
        "{any:?}"
    );
    assert!(
        any.iter().filter(|lost| critical(lost)).count() > 15,
        "{any:?}"
    );
    // An opponent-classed 859 worn alone without any unclassed marking slot never sets `+0x2B7`
    // bit `0x40` (`0x5796A0`), so `0x570ED0` answers 0 even against class 9.
    let (unmarked, _) = struck_rarely((9, opensacred_rules::fight::CRITICAL, 10_000), 9);
    assert!(unmarked.iter().all(|&lost| lost == 100), "{unmarked:?}");
    // With a valid unclassed marking slot worn alongside it, class 9's slot misses side 8 and
    // crits side 9.
    let mark = || item_of((0, opensacred_rules::fight::LUCK, 1));
    let (other, _) = struck_rarely_items(
        vec![
            item_of((9, opensacred_rules::fight::CRITICAL, 10_000)),
            mark(),
        ],
        8,
    );
    assert!(other.iter().all(|&lost| lost == 100), "{other:?}");
    let (its, _) = struck_rarely_items(
        vec![
            item_of((9, opensacred_rules::fight::CRITICAL, 10_000)),
            mark(),
        ],
        9,
    );
    assert!(
        its.iter().filter(|lost| critical(lost)).count() > 15,
        "{its:?}"
    );
}

#[test]
fn the_heros_wounds_and_gold_piles_reach_the_struck_creature() {
    // docs/re/fight.md, "The rare effects", 867: no roll, the damage raised by the share of its
    // own health lost; 856: a roll below its chance makes the struck one drop a gold pile, held
    // at most at the damage and its health before the hit.
    let (wounded, piles) = struck_rarely((0, opensacred_rules::fight::WOUNDS, 100), 8);
    let raised = opensacred_rules::fight::wounded(100, 100.0, (50, 1_000), &Rules::default().0);
    assert!(raised > 100, "{raised}");
    assert!(wounded.iter().all(|&lost| lost == raised), "{wounded:?}");
    assert!(piles.is_empty());
    let (lost, piles) = struck_rarely((0, opensacred_rules::fight::GOLD_PILE, 10_000), 8);
    assert!(lost.iter().all(|&lost| lost == 100), "{lost:?}");
    assert!(piles.len() > 10, "{piles:?}");
    assert!(piles.iter().all(|&(_, most)| most == 100), "{piles:?}");
}

/// How many of 200 strikes of a creature of `A` 100 landed on the hero of `D` 100, its defending
/// slot in play where `defends`.
fn landed_on_the_hero(defends: bool) -> usize {
    let mut app = resolving();
    let world = app.world_mut();
    let hero = world
        .spawn((
            fighter(100.0, 100.0, 5.0),
            Health {
                current: 1_000_000,
                most: 1_000_000,
                level: 1,
            },
            Body::standing(),
            GlobalTransform::default(),
            crate::hero_defence::Defending::playing(defends),
        ))
        .id();
    let creature = creatures_of(world, 8, 1)[0];
    world
        .entity_mut(creature)
        .insert(fighter(100.0, 100.0, 5.0));
    for _ in 0..200 {
        world.write_message(hit_of(creature, hero, None));
    }
    app.update();
    app.world_mut()
        .resource_mut::<Messages<Struck>>()
        .drain()
        .filter(|struck| struck.target == hero && struck.damage > 0)
        .count()
}

#[test]
fn a_strike_at_the_hero_whose_defending_slot_is_in_play_meets_its_defence_eight_times() {
    // docs/re/fight.md, "The hero's defence", "What it gives": an attacker of `A` equal to the
    // hero's `D` hits it in one case of nine where it hit in one of two.
    let plain = landed_on_the_hero(false);
    let defended = landed_on_the_hero(true);
    assert!((70..=130).contains(&plain), "{plain}");
    assert!((5..=45).contains(&defended), "{defended}");
}

/// Whether `hit` took any of its target's health, which the target gets back.
fn takes(app: &mut App, hit: Hit) -> bool {
    app.world_mut().write_message(hit);
    app.update();
    let mut health = app.world_mut().get_mut::<Health>(hit.target).unwrap();
    let took = health.current < health.most;
    health.current = health.most;
    took
}

/// The fixed physical damages of the hits of the entry's tests.
const BLOW: Option<[f32; 4]> = Some([100.0, 0.0, 0.0, 0.0]);

/// Spawns a hero of 1,000 health at the world's origin in `world`.
fn hero_in(world: &mut World) -> Entity {
    world
        .spawn((
            fighter(200.0, 10.0, 20.0),
            Health {
                current: 1_000,
                most: 1_000,
                level: 1,
            },
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id()
}

#[test]
fn a_hit_at_a_hero_in_a_talk_or_at_the_one_it_talks_with_in_its_first_tick_takes_nothing() {
    // docs/re/netscript.md, "The talk's start".
    let mut app = resolving();
    let world = app.world_mut();
    let hero = hero_in(world);
    let creatures = creatures_of(world, 5, 2);
    let (monster, listener) = (creatures[0], creatures[1]);
    // The hero talks from its talk's start (the AI's state 10), on its way to the one it talks
    // with, which talks once the talk opens, in its first tick alone.
    world
        .entity_mut(hero)
        .insert(crate::talk::Talking::with(listener, false));
    assert!(!takes(&mut app, hit_of(monster, hero, BLOW)));
    assert!(takes(&mut app, hit_of(hero, listener, BLOW)));
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::talk::Talking::with(listener, true));
    assert!(!takes(&mut app, hit_of(monster, hero, BLOW)));
    assert!(!takes(&mut app, hit_of(hero, listener, BLOW)));
    let mut later = crate::talk::Talking::with(listener, true);
    later.first_ends();
    app.world_mut().entity_mut(hero).insert(later);
    assert!(!takes(&mut app, hit_of(monster, hero, BLOW)));
    assert!(takes(&mut app, hit_of(hero, listener, BLOW)));
    app.world_mut()
        .entity_mut(hero)
        .remove::<crate::talk::Talking>();
    assert!(takes(&mut app, hit_of(monster, hero, BLOW)));
    assert!(takes(&mut app, hit_of(hero, listener, BLOW)));
}

#[test]
fn a_hit_at_a_hero_making_an_art_of_the_bit_0x10_takes_its_health() {
    // docs/re/fight.md, "A strike at a holder of the bit `0x10`": the Seraphim's 1018 and the
    // jumps spare their maker what follows the damage, not the damage.
    let mut app = resolving();
    let world = app.world_mut();
    let hero = hero_in(world);
    let monster = creatures_of(world, 5, 1)[0];
    for art in [1003, 1010, 1017, 1018, 1019] {
        app.world_mut().entity_mut(hero).insert((
            crate::making::Making {
                art,
                target: monster,
                point: None,
                level: None,
            },
            crate::making::Playing::stand_in(monster),
        ));
        assert!(takes(&mut app, hit_of(monster, hero, BLOW)), "{art}");
    }
}

#[test]
fn a_poisons_tick_from_a_poisoner_beyond_1500_or_hired_takes_nothing() {
    let mut app = resolving();
    let world = app.world_mut();
    let hero = hero_in(world);
    let poisoner = creatures_of(world, 5, 1)[0];
    let tick = Hit {
        word: Word::Tick,
        ..hit_of(poisoner, hero, Some([0.0, 0.0, 0.0, 8.0]))
    };
    let stand = |app: &mut App, at: Vec3| {
        *app.world_mut()
            .get_mut::<GlobalTransform>(poisoner)
            .unwrap() = GlobalTransform::from_translation(at);
    };
    stand(&mut app, Vec3::new(1_600.0, 0.0, 0.0));
    assert!(!takes(&mut app, tick));
    // 1,500 off in the plane, whatever the height.
    stand(&mut app, Vec3::new(0.0, 900.0, 1_500.0));
    assert!(takes(&mut app, tick));
    stand(&mut app, Vec3::new(-1_500.5, 0.0, 0.0));
    assert!(!takes(&mut app, tick));
    // Hired since: of a side that is the heroes' friend (`followers::hire`).
    stand(&mut app, Vec3::ZERO);
    assert!(takes(&mut app, tick));
    app.world_mut()
        .get_mut::<crate::ai::Mind>(poisoner)
        .unwrap()
        .side = 3;
    assert!(!takes(&mut app, tick));
}

#[test]
fn a_poisons_tick_takes_from_its_dying_poisoner_and_nothing_from_a_gone_one() {
    // docs/re/fight.md, "The poison": the tick is sent from the poisoner as it stands; its entry
    // drops it where the poisoner names no object.
    let mut app = resolving();
    let world = app.world_mut();
    let hero = hero_in(world);
    let poisoner = creatures_of(world, 5, 1)[0];
    let tick = Hit {
        word: Word::Tick,
        ..hit_of(poisoner, hero, Some([0.0, 0.0, 0.0, 8.0]))
    };
    app.world_mut()
        .entity_mut(poisoner)
        .insert(crate::npcs::Dies::default());
    assert!(takes(&mut app, tick));
    app.world_mut().despawn(poisoner);
    assert!(!takes(&mut app, tick));
}

#[test]
fn a_creatures_hit_takes_by_the_sides_turned_over_and_a_ridden_horse_stands_by_its_rider() {
    let mut app = resolving();
    let world = app.world_mut();
    let hero = hero_in(world);
    let monsters = creatures_of(world, 5, 2);
    let guard = creatures_of(world, 7, 1)[0];
    let horse = creatures_of(world, 4, 1)[0];
    // The side 5 is a friend of its own and of the horses' 4, hostile to the soldiers' 7.
    assert!(!takes(&mut app, hit_of(monsters[0], monsters[1], BLOW)));
    assert!(takes(&mut app, hit_of(monsters[0], guard, BLOW)));
    assert!(takes(&mut app, hit_of(guard, monsters[0], BLOW)));
    assert!(!takes(&mut app, hit_of(monsters[0], horse, BLOW)));
    // Either one's sides turned over turn the answer over.
    app.world_mut()
        .get_mut::<crate::ai::Mind>(monsters[1])
        .unwrap()
        .turned = true;
    assert!(takes(&mut app, hit_of(monsters[0], monsters[1], BLOW)));
    assert!(takes(&mut app, hit_of(monsters[1], monsters[0], BLOW)));
    assert!(!takes(&mut app, hit_of(monsters[1], guard, BLOW)));
    // A ridden horse is of its rider's side, struck or striking.
    app.world_mut()
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(hero, None));
    assert!(takes(&mut app, hit_of(monsters[0], horse, BLOW)));
    assert!(takes(&mut app, hit_of(horse, monsters[0], BLOW)));
    assert!(!takes(&mut app, hit_of(horse, guard, BLOW)));
    assert!(!takes(&mut app, hit_of(hero, horse, BLOW)));
    // One's own effect strikes it whatever its side.
    assert!(takes(&mut app, hit_of(guard, guard, BLOW)));
}

/// What a creature lost to the hero's fixed hit of 500, the hero holding a bow where `bow`, else
/// a sword, under the multi-shot of the whole value 3 where `multi`, the hit an arrow's where
/// `arrow`, else a spell's object's.
fn lost_under_multi_shot(multi: bool, bow: bool, arrow: bool) -> u32 {
    let mut app = resolving();
    let world = app.world_mut();
    let holding = Holding(Holds {
        weapon: true,
        ranged: bow,
        ..Holds::default()
    });
    let mut effects = crate::effects::Effects::default();
    if multi {
        let shot = opensacred_rules::fight::Effect {
            whole: 3,
            ..opensacred_rules::fight::Effect::new(opensacred_rules::arrows::MULTI_SHOT, 3.0)
        };
        effects.add(shot, 60.0);
    }
    let hero = world
        .spawn((
            fighter(200.0, 10.0, 20.0),
            holding,
            effects,
            Body::standing(),
            GlobalTransform::default(),
        ))
        .id();
    let struck = creatures_of(world, 8, 1)[0];
    world.write_message(Hit {
        object: !arrow,
        ranged: arrow,
        ..hit_of(hero, struck, Some([500.0, 0.0, 0.0, 0.0]))
    });
    app.update();
    1_000 - app.world().get::<Health>(struck).unwrap().current
}

#[test]
fn the_multi_shot_lowers_every_hit_of_its_bearer_with_a_bow_in_hand_once() {
    // `Multipfeil` 0.83 cubed, 0.5717869, on a spell's hit and on an arrow's, each once.
    let lowered =
        |lost: u32, whole: u32| (f64::from(lost) - f64::from(whole) * 0.571_786_9).abs() <= 1.0;
    let whole = lost_under_multi_shot(false, true, false);
    assert!(whole > 100, "{whole}");
    let spell = lost_under_multi_shot(true, true, false);
    assert!(lowered(spell, whole), "{spell} of {whole}");
    let whole_arrow = lost_under_multi_shot(false, true, true);
    let arrow = lost_under_multi_shot(true, true, true);
    assert!(lowered(arrow, whole_arrow), "{arrow} of {whole_arrow}");
    // With a sword in hand it lowers nothing.
    assert_eq!(lost_under_multi_shot(true, false, false), whole);
}

#[test]
fn lethal_and_non_lethal_hits_emit_speak_hit_using_pre_hit_health() {
    let run = |current: u32, most: u32, dmg: f32| -> Vec<crate::voices::Speak> {
        let mut app = resolving();
        let world = app.world_mut();
        let hero = world
            .spawn((
                fighter(200.0, 10.0, 20.0),
                Holding::default(),
                Body::standing(),
                GlobalTransform::default(),
            ))
            .id();
        let mut mind = crate::ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 8),
        );
        mind.side = 8;
        let target = world
            .spawn((
                fighter(10.0, 10.0, 20.0),
                Health {
                    current,
                    most,
                    level: 1,
                },
                mind,
                GlobalTransform::default(),
            ))
            .id();
        world.write_message(Hit {
            ..hit_of(hero, target, Some([dmg, 0.0, 0.0, 0.0]))
        });
        app.update();
        app.world_mut()
            .resource_mut::<Messages<crate::voices::Speak>>()
            .drain()
            .collect()
    };
    // 5/10 -> 0/10 (50% pre-hit): lethal hit still emits NORMAL_HIT (Sharifa, docs/re/sound.md).
    let lethal_normal = run(5, 10, 50.0);
    assert_eq!(lethal_normal.len(), 1);
    assert_eq!(lethal_normal[0].group, crate::voices::NORMAL_HIT);
    // 30/100 -> 20/100 (30% pre-hit, 20% post-hit): uses pre-hit 30% -> NORMAL_HIT.
    let non_lethal = run(30, 100, 10.0);
    assert_eq!(non_lethal.len(), 1);
    assert_eq!(non_lethal[0].group, crate::voices::NORMAL_HIT);
    // 25/100 -> 0/100 (25% pre-hit < 26%): lethal hit emits CRITICAL_HIT.
    let lethal_crit = run(25, 100, 50.0);
    assert_eq!(lethal_crit.len(), 1);
    assert_eq!(lethal_crit[0].group, crate::voices::CRITICAL_HIT);
}

#[test]
fn a_creature_of_the_class_10_that_kills_the_hero_earns_its_fixed_amount_and_a_goblin_nothing() {
    // docs/re/fight.md, "The hero's levels" (seen): on bronze a flying lizard 35 of level 4 that
    // killed the hero of level 1 earned 1,466; a goblin warrior 76 of level 4 nothing.
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 10.0,
    });
    let kill = |(creature, class): (u32, u8)| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Hit>()
            .add_message::<Kill>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::PileFromHit>()
            .add_message::<crate::sfx::Play>()
            .insert_resource(Dice(Rng::of(0, 0, 0)))
            .init_resource::<Experience>()
            .init_resource::<crate::statistics::Tally>()
            .init_resource::<Rules>()
            .add_systems(Update, resolve);
        let world = app.world_mut();
        let health = |current| Health {
            current,
            most: 1_000,
            level: 1,
        };
        let mut mind = crate::ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (creature, class),
        );
        mind.level = 4;
        assert!(mind.hostile(), "{creature}");
        let killer = world
            .spawn((combat, health(500), mind, GlobalTransform::default()))
            .id();
        let hero = world
            .spawn((
                combat,
                health(10),
                crate::hero::Body::standing(),
                GlobalTransform::default(),
            ))
            .id();
        world.write_message(Hit {
            attacker: killer,
            target: hero,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([100.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
        app.update();
        let world = app.world_mut();
        assert_eq!(world.get::<Health>(hero).unwrap().current, 0);
        let kills: Vec<Kill> = world.resource_mut::<Messages<Kill>>().drain().collect();
        assert!(
            kills
                .iter()
                .all(|kill| kill.killer == killer && kill.victim == hero)
        );
        kills
            .iter()
            .map(|kill| (kill.earns, kill.fixed))
            .collect::<Vec<_>>()
    };
    assert_eq!(kill((35, 10)), [(true, Some(1_466))]);
    assert_eq!(kill((76, 2)), []);
}

#[test]
fn an_underworld_hunters_strike_at_its_hunted_one_is_a_thousandfold() {
    // docs/re/fight.md, "Health": the attacker's own factors (`0x56D06E`–`0x56D09F`).
    let lost_to = |hunter: u32, hunted: u32| {
        let mut app = resolving();
        let world = app.world_mut();
        let [striker, struck] = creatures_of(world, 2, 2)[..] else {
            unreachable!()
        };
        world.get_mut::<crate::ai::Mind>(striker).unwrap().creature = hunter;
        world.get_mut::<crate::ai::Mind>(struck).unwrap().creature = hunted;
        let mut health = world.get_mut::<Health>(struck).unwrap();
        (health.current, health.most) = (1_000_000, 1_000_000);
        world.write_message(hit_of(striker, struck, Some([100.0, 0.0, 0.0, 0.0])));
        app.update();
        1_000_000 - app.world().get::<Health>(struck).unwrap().current
    };
    // The hunted one striking its hunter takes no factor; each sum is rounded whole.
    let plain = lost_to(188, 189);
    assert!(plain > 1, "{plain}");
    for (hunter, hunted) in [(189, 188), (334, 245)] {
        let lost = lost_to(hunter, hunted);
        assert!(
            lost.abs_diff(1_000 * plain) <= 501,
            "{hunter} at {hunted}: {lost} against {plain}"
        );
    }
}

#[test]
fn an_underworld_hunters_hunted_one_bursts_as_it_dies_and_the_hunter_does_not() {
    // docs/re/fight.md, "The hero's levels": `0x4E8DA0(1, 2)` at `0x5337FF`.
    let dies_of = |killer: u32, victim: u32| {
        let mut app = resolving();
        let world = app.world_mut();
        let [striker, struck] = creatures_of(world, 2, 2)[..] else {
            unreachable!()
        };
        world.get_mut::<crate::ai::Mind>(striker).unwrap().creature = killer;
        world.get_mut::<crate::ai::Mind>(struck).unwrap().creature = victim;
        world.get_mut::<Health>(struck).unwrap().current = 10;
        world.write_message(hit_of(striker, struck, Some([100.0, 0.0, 0.0, 0.0])));
        app.update();
        let world = app.world();
        assert_eq!(world.get::<Health>(struck).unwrap().current, 0);
        world.get::<crate::undead::Bursts>(struck).is_some()
    };
    assert!(dies_of(189, 188));
    assert!(dies_of(334, 245));
    assert!(!dies_of(188, 189));
}

#[test]
fn a_spells_object_strikes_its_casters_foes_a_creatures_the_heros_follower_too() {
    let mut world = World::new();
    let [caster, hero, fellow, follower] = std::array::from_fn(|_| world.spawn_empty().id());
    let mind = |side: u8| {
        let mut mind = crate::ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (312, 10),
        );
        mind.side = side;
        mind
    };
    let (monster, hired) = (mind(2), mind(crate::followers::HIRED_SIDE));
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = crate::crowd::InTheWay {
        stands: opensacred_rules::ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let body = Body::standing();
    let creatures = [(caster, &monster), (fellow, &monster), (follower, &hired)];
    let foes = |by: (Entity, bool, Option<&crate::ai::Mind>)| {
        object_foes(
            by,
            [(hero, Vec3::ZERO, &body, &health)],
            creatures
                .iter()
                .map(|&(target, mind)| (target, Vec3::ZERO, &way, mind, &health, None)),
            None,
        )
        .into_iter()
        .map(|(target, ..)| target)
        .collect::<Vec<_>>()
    };
    // A monster's strikes the hero, then the hero's follower; neither itself nor its fellow.
    assert_eq!(foes((caster, false, Some(&monster))), vec![hero, follower]);
    // The hero's strikes the monsters, not its follower.
    assert_eq!(foes((hero, true, None)), vec![caster, fellow]);
    // A monster's gone from the world strikes none.
    assert!(foes((caster, false, None)).is_empty());
}

#[test]
fn a_creature_off_the_timer_regenerates_none_until_it_runs_again() {
    // docs/re/movement.md, "The active sectors": the update that regenerates it stands
    // (`0x562730`).
    let mut tick = crate::frame::WorldTick::default();
    tick.seconds = Some(1.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(tick)
        .init_resource::<Rules>()
        .init_resource::<crate::crowd::Nearest>()
        .add_systems(Update, regenerate);
    let creature = app
        .world_mut()
        .spawn((
            Health {
                current: 10,
                most: 100,
                level: 1,
            },
            Regenerates::new(1_000.0),
            crate::sectors::OffTimer,
        ))
        .id();
    let health = |app: &App| app.world().get::<Health>(creature).unwrap().current;
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(health(&app), 10);
    app.world_mut()
        .entity_mut(creature)
        .remove::<crate::sectors::OffTimer>();
    for _ in 0..10 {
        app.update();
    }
    assert!(health(&app) > 10, "{}", health(&app));
}

#[test]
fn the_tentacles_kill_of_an_undead_that_would_rise_is_its_last_death_its_rewards_given() {
    // docs/decisions/fight.md, "The undead's death under the tentacles is its last": the
    // console's kill as the hero's, by dice by which the magic skeleton rises.
    let combat = Combat(opensacred_rules::fight::Combat {
        attack: 10.0,
        defence: 10.0,
        damage: [[0.0; 2]; 4],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10.0,
        defence_base: 10.0,
    });
    let run = |tentacled: bool| {
        let mut world = World::new();
        world.insert_resource(Dice(Rng::of(1, 0, 0)));
        world.init_resource::<Experience>();
        world.init_resource::<Rules>();
        let mut effects = crate::effects::Effects::default();
        if tentacled {
            effects.add(
                opensacred_rules::fight::Effect {
                    id: opensacred_rules::spells::TENTACLED,
                    whole: 2,
                    value: 0.0,
                    art: u32::from(opensacred_rules::spells::TENTACLES),
                    level: 0,
                },
                30.0,
            );
        }
        world.spawn((Transform::default(), crate::hero::Body::standing(), effects));
        let mind = crate::ai::Mind::new(
            Vec3::ZERO,
            opensacred_rules::ways::HOSTILE,
            (false, false),
            None,
            [70.0, 180.0],
            (48, 1),
        );
        let health = Health {
            current: 50,
            most: 50,
            level: 7,
        };
        let skeleton = world
            .spawn((
                Transform::from_xyz(100.0, 0.0, 0.0),
                health,
                mind,
                combat,
                Worth([100, 0]),
            ))
            .id();
        let lines = world.run_system_cached_with(kill, 5).unwrap().unwrap();
        assert_eq!(lines.len(), 2, "{lines:?}");
        let rises = world.get::<Dies>(skeleton).map(|dies| dies.rises);
        (rises, world.resource::<Experience>().points)
    };
    // Alone, it falls to rise again and gives nothing.
    assert_eq!(run(false), (Some(true), 0));
    // Under the tentacles it dies its last death and gives its experience.
    let (rises, points) = run(true);
    assert_eq!(rises, Some(false));
    assert!(points > 0);
}

#[test]
fn a_creature_making_an_art_of_the_bit_0x10_is_spared_set_blows() {
    // docs/re/fight.md, "A strike at a holder of the bit `0x10`" (#5482): `fight::spared` checks
    // `creature_arts::Makes::bars_walks`, so an ice druid making 1018 is spared set blows where a
    // plain creature or one making 1059 takes them.
    let blows = |makes: Option<crate::creature_arts::Makes>| {
        let mut app = resolving();
        let world = app.world_mut();
        let hero = hero_in(world);
        let mut holding = opensacred_rules::fight::Holds::default();
        holding.sets.flags = opensacred_rules::set_bonuses::FIREBALLS;
        world.entity_mut(hero).insert(Holding(holding));
        let druid = creatures_of(world, 5, 1)[0];
        if let Some(makes) = makes {
            world.entity_mut(druid).insert(makes);
        }
        world.write_message(hit_of(hero, druid, BLOW));
        app.update();
        app.world_mut()
            .resource_mut::<Messages<SetBlow>>()
            .drain()
            .count()
    };
    assert_eq!(
        blows(Some(crate::creature_arts::Makes::for_test(
            1018,
            Entity::PLACEHOLDER,
            true
        ))),
        0
    );
    assert_eq!(
        blows(Some(crate::creature_arts::Makes::for_test(
            1059,
            Entity::PLACEHOLDER,
            false
        ))),
        1
    );
    assert_eq!(blows(None), 1);
}

#[test]
fn blow_target_reflects_zeroed_damage_from_shaddar_ward_and_knock_down() {
    let resolve_blow = |setup: fn(&mut World) -> (Entity, Entity)| -> crate::sfx::Blow {
        let mut app = resolving();
        let (attacker, target) = setup(app.world_mut());
        app.world_mut()
            .write_message(hit_of(attacker, target, Some([50.0, 0.0, 0.0, 0.0])));
        app.update();
        let blows: Vec<crate::sfx::Blow> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Blow>>()
            .drain()
            .collect();
        assert_eq!(blows.len(), 1, "{blows:?}");
        blows[0]
    };

    // 1. Shaddar's ward zeroes damage from an unmarked attacker -> `landed == false`.
    let shaddar = resolve_blow(|world| {
        let hero = hero_in(world);
        let shaddar = creatures_of(world, 5, 1)[0];
        world.get_mut::<crate::ai::Mind>(shaddar).unwrap().creature =
            opensacred_rules::shaddar::SHADDAR;
        (hero, shaddar)
    });
    assert!(
        matches!(shaddar, crate::sfx::Blow::Target { landed: false, .. }),
        "{shaddar:?}"
    );

    // 2. A `Downed` hero takes zero damage -> `landed == false`.
    let downed = resolve_blow(|world| {
        let hero = hero_in(world);
        world.entity_mut(hero).insert(Downed {
            left: 2.0,
            from: Vec3::ZERO,
            thrown: 0.0,
        });
        let foe = creatures_of(world, 5, 1)[0];
        (foe, hero)
    });
    assert!(
        matches!(downed, crate::sfx::Blow::Target { landed: false, .. }),
        "{downed:?}"
    );

    // 3. A normal living hero takes positive damage -> `landed == true`.
    let normal = resolve_blow(|world| {
        let hero = hero_in(world);
        let foe = creatures_of(world, 5, 1)[0];
        (foe, hero)
    });
    assert!(
        matches!(normal, crate::sfx::Blow::Target { landed: true, .. }),
        "{normal:?}"
    );
}

#[test]
fn bare_handed_blow_target_truncates_physical_damage_at_one() {
    let resolve_fixed = |physical: f32, fire: f32| -> (crate::sfx::Blow, f32) {
        let mut app = resolving();
        let hero = hero_in(app.world_mut());
        let foe = creatures_of(app.world_mut(), 5, 1)[0];
        app.world_mut().get_mut::<Combat>(foe).unwrap().0.resistance = [0.0; 4];
        app.world_mut()
            .write_message(hit_of(hero, foe, Some([physical, fire, 0.0, 0.0])));
        app.update();
        let blows: Vec<crate::sfx::Blow> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Blow>>()
            .drain()
            .collect();
        let struck: Vec<Struck> = app
            .world_mut()
            .resource_mut::<Messages<Struck>>()
            .drain()
            .collect();
        assert_eq!(blows.len(), 1, "{blows:?}");
        let through = struck[0].through.expect("landed strike")[0];
        (blows[0], through)
    };

    // Physical < 1.0 (0.9999 after `weight` on 1.0 vs 0 resistance) truncates `+0x0C` to 0
    // while fire damage still makes the hit land (`damage > 0`).
    let (sub_unit, sub_through) = resolve_fixed(1.0, 5.0);
    assert!(sub_through > 0.0 && sub_through < 1.0, "{sub_through}");
    assert!(
        matches!(
            sub_unit,
            crate::sfx::Blow::Target {
                landed: true,
                physical: false,
                ..
            }
        ),
        "{sub_unit:?}"
    );

    // Physical >= 1.0 (`2.0` -> `1.9998` after `weight`) sets `physical: true`.
    let (whole_unit, whole_through) = resolve_fixed(2.0, 5.0);
    assert!(whole_through >= 1.0, "{whole_through}");
    assert!(
        matches!(
            whole_unit,
            crate::sfx::Blow::Target {
                landed: true,
                physical: true,
                ..
            }
        ),
        "{whole_unit:?}"
    );
}

#[test]
fn turned_killer_and_side_7_spider_set_drop_as_hero_on_hostile_death() {
    let kill_with = |creature: u32, side: u8, turned: bool| -> (bool, bool, bool) {
        let mut app = resolving();
        let world = app.world_mut();
        let killer = creatures_of(world, 2, 1)[0];
        let mut mind = world.get_mut::<crate::ai::Mind>(killer).unwrap();
        mind.creature = creature;
        mind.side = side;
        mind.turned = turned;
        let mut killer_combat = world.get_mut::<Combat>(killer).unwrap();
        killer_combat.0.attack = 100_000.0;
        killer_combat.0.attack_base = 100_000.0;
        let victim = creatures_of(world, 8, 1)[0];
        world.get_mut::<Health>(victim).unwrap().current = 1;
        let mut victim_combat = world.get_mut::<Combat>(victim).unwrap();
        victim_combat.0.defence = 0.0;
        victim_combat.0.defence_base = 0.0;
        victim_combat.0.resistance = [0.0; 4];
        world.write_message(hit_of(killer, victim, Some([50.0, 0.0, 0.0, 0.0])));
        app.update();
        let dies = app
            .world()
            .get::<crate::npcs::Dies>(victim)
            .expect("victim died");
        (dies.by_creature, dies.by_follower, dies.drop_as_hero)
    };

    // Effect-14-turned creature (`+0x1F4` bit `0x40000`) receives local-hero drop credit.
    assert_eq!(kill_with(76, 8, true), (true, false, true));

    // Type-71 spider on side 7 receives local-hero drop credit.
    assert_eq!(
        kill_with(71, opensacred_rules::minds::SOLDIERS, false),
        (true, false, true)
    );

    // Ordinary creature or non-side-7 type-71 spider (on side 13, hostile to all) does not.
    assert_eq!(kill_with(71, 13, false), (true, false, false));
    assert_eq!(kill_with(76, 13, false), (true, false, false));
}

#[test]
fn opponent_marks_ridden_horse_as_mounted_for_class_0x81_bonuses() {
    let mounted = opponent((false, true), None, (None, None, None));
    assert!(mounted.mounted);
    let unmounted = opponent((false, false), None, (None, None, None));
    assert!(!unmounted.mounted);

    let mut bonus_item = ItemValues::default();
    bonus_item.bonuses[0] = opensacred_rules::fight::Bonus {
        condition: 0x81,
        effect: 801,
        value: 25,
    };
    assert_eq!(
        against_class(&[bonus_item], [0.0; 6], mounted).ends[0],
        25.0
    );
    assert_eq!(
        against_class(&[bonus_item], [0.0; 6], unmounted).ends[0],
        0.0
    );
}

#[test]
fn records_applies_creature_pak_opponent_class_bonuses_on_hero_and_npc() {
    let damage_against = |target_class: u8, bonus_class: u8| -> u32 {
        let mut app = resolving();
        let world = app.world_mut();
        let hero = hero_in(world);
        // Hero carries a Creature.pak bonus of +100% physical damage (kind 0, target 1, val 100)
        // against `bonus_class`.
        let mut base = opensacred_rules::fight::Base::default();
        base.bonus_class[0] = bonus_class;
        base.bonus[0] = [0, 1];
        base.bonus_value[0] = 100;
        world.entity_mut(hero).insert(Base(base));
        let mut hc = world.get_mut::<Combat>(hero).unwrap();
        hc.0.damage = [[10.0, 10.0], [0.0; 2], [0.0; 2], [0.0; 2]];
        hc.0.multipliers = [1.0; 4];
        hc.0.attack = 10_000.0;
        hc.0.attack_base = 10_000.0;

        let foe = creatures_of(world, 2, 1)[0];
        world.get_mut::<crate::ai::Mind>(foe).unwrap().class = target_class;
        world.get_mut::<Combat>(foe).unwrap().0.resistance = [0.0; 4];
        world.get_mut::<Health>(foe).unwrap().current = 500;
        world.get_mut::<Health>(foe).unwrap().most = 500;

        world.write_message(hit_of(hero, foe, None));
        app.update();
        500 - app.world().get::<Health>(foe).unwrap().current
    };

    // Matching opponent Creature.pak class (5 == 5) doubles physical damage vs non-matching (2 != 5).
    let unmatched = damage_against(2, 5);
    let matched = damage_against(5, 5);
    assert!(
        matched > unmatched,
        "matched={matched} unmatched={unmatched}"
    );

    // Defender NPC's `Arms.base` bonus against hero class (1) raises its physical resistance.
    let npc_dmg_taken = |bonus_class: u8| -> u32 {
        let mut app = resolving();
        let world = app.world_mut();
        let hero = hero_in(world);
        let mut hc = world.get_mut::<Combat>(hero).unwrap();
        hc.0.damage = [[50.0, 50.0], [0.0; 2], [0.0; 2], [0.0; 2]];
        hc.0.multipliers = [1.0; 4];
        hc.0.attack = 10_000.0;
        hc.0.attack_base = 10_000.0;

        let foe = creatures_of(world, 2, 1)[0];
        let mut npc_base = opensacred_rules::fight::Base::default();
        npc_base.bonus_class[0] = bonus_class;
        npc_base.bonus[0] = [0, 5]; // +200% physical resistance factor
        npc_base.bonus_value[0] = 200;
        world
            .entity_mut(foe)
            .insert(crate::npcs::Arms::for_test(npc_base, &[], &[]));
        let mut fc = world.get_mut::<Combat>(foe).unwrap();
        fc.0.resistance = [50.0, 0.0, 0.0, 0.0];
        fc.0.resistance_factors = [1.0; 4];
        world.get_mut::<Health>(foe).unwrap().current = 500;
        world.get_mut::<Health>(foe).unwrap().most = 500;

        world.write_message(hit_of(hero, foe, None));
        app.update();
        500 - app.world().get::<Health>(foe).unwrap().current
    };
    assert!(npc_dmg_taken(opensacred_rules::minds::HEROES) < npc_dmg_taken(5));
}

#[test]
fn enters_accepts_hero_hits_on_black_riders_ridden_horse_and_keeps_mounted_opponent() {
    let mut app = resolving();
    let world = app.world_mut();
    let hero = hero_in(world);
    {
        let mut hc = world.get_mut::<Combat>(hero).unwrap();
        hc.0.damage = [[50.0, 50.0], [0.0; 2], [0.0; 2], [0.0; 2]];
        hc.0.multipliers = [1.0; 4];
        hc.0.attack = 10_000.0;
        hc.0.attack_base = 10_000.0;
    }
    // Hostile side-5 black rider (`256`) seated on side-5 black horse (`261`, `Ridden`).
    const UNDEAD_SIDE: u8 = 5;
    let empty_combat = || {
        Combat(opensacred_rules::fight::combat(
            &opensacred_rules::fight::Base::default(),
            1,
            Holds::default(),
            &[],
            &opensacred_rules::fight::Rules::default(),
        ))
    };
    let mut rider_mind = crate::ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (true, false),
        None,
        [100.0, 200.0],
        (opensacred_rules::minds::BLACK_RIDER, 9),
    );
    rider_mind.side = UNDEAD_SIDE;
    rider_mind.rides = true;
    let black_rider = world.spawn((Transform::default(), rider_mind)).id();
    let mut horse_mind = crate::ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [100.0, 200.0],
        (opensacred_rules::minds::BLACK_HORSE, 4),
    );
    horse_mind.side = UNDEAD_SIDE;
    let black_horse = world
        .spawn((
            Transform::default(),
            horse_mind.clone(),
            empty_combat(),
            Health {
                current: 500,
                most: 500,
                level: 1,
            },
            crate::riding::Ridden::by(black_rider, None),
        ))
        .id();
    // Hero's own ridden horse (`Ridden { rider: hero }`) stays friendly to hero hits.
    let mut hero_horse_mind = crate::ai::Mind::new(
        Vec3::ZERO,
        0,
        (false, false),
        None,
        [100.0, 200.0],
        (550, 4),
    );
    hero_horse_mind.side = opensacred_rules::minds::HEROES;
    let hero_horse = world
        .spawn((
            Transform::default(),
            hero_horse_mind,
            empty_combat(),
            Health {
                current: 500,
                most: 500,
                level: 1,
            },
            crate::riding::Ridden::by(hero, None),
        ))
        .id();

    world.write_message(hit_of(hero, black_horse, None));
    world.write_message(hit_of(hero, hero_horse, None));
    app.update();

    assert!(
        app.world().get::<Health>(black_horse).unwrap().current < 500,
        "hero hit on ridden black horse must land"
    );
    assert_eq!(
        app.world().get::<Health>(hero_horse).unwrap().current,
        500,
        "hero hit on hero's own ridden horse must be rejected"
    );
    // `opponent` keeps `side == 5` and `mounted == true` for any `Ridden` black horse (#6383).
    let opp = opponent((false, true), Some(&horse_mind), (None, None, None));
    assert_eq!(opp.side, UNDEAD_SIDE);
    assert!(opp.mounted);
}

#[test]
fn critical_knockdown_hit_throws_hero_off_without_felling_horse() {
    // Find a seed where the knock-down coin toss (`below(2) == 0`) AND critical hit both proc.
    let mut tested = false;
    let striker_combat = Combat(opensacred_rules::fight::Combat {
        attack: 10_000.0,
        defence: 10.0,
        damage: [[200.0, 200.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10_000.0,
        defence_base: 10.0,
    });
    for seed in 0..64_usize {
        let mut app = resolving();
        app.insert_resource(Dice(opensacred_rules::spawning::Rng::of(0, 0, seed)));
        let world = app.world_mut();
        let hero = hero_in(world);
        let horse = world
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                Health {
                    current: 400,
                    most: 400,
                    level: 1,
                },
                crate::riding::Ridden::by(hero, None),
            ))
            .id();
        world.entity_mut(hero).insert((
            Health {
                current: 90,
                most: 90,
                level: 1,
            },
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ));
        let mut foe_mind = crate::ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [100.0, 200.0],
            (2, 5),
        );
        foe_mind.level = 10;
        let foe = world
            .spawn((
                striker_combat,
                foe_mind,
                Health {
                    current: 500,
                    most: 500,
                    level: 10,
                },
                GlobalTransform::default(),
                wearing_effect(opensacred_rules::fight::CRITICAL, 1_000),
            ))
            .id();
        world.write_message(Hit {
            attacker: foe,
            target: hero,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([200.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
        app.update();
        if app.world().get::<Downed>(hero).is_some()
            && app.world().get::<Health>(hero).unwrap().current == 0
        {
            // Critical knock-down killed the thrown-off hero, and the horse stayed alive unhurt!
            assert!(app.world().get::<crate::riding::Seat>(hero).is_none());
            assert!(app.world().get::<Dies>(horse).is_none());
            assert_eq!(app.world().get::<Health>(horse).unwrap().current, 400);
            tested = true;
            break;
        }
    }
    assert!(tested, "expected a seed where knock-down + critical proc");
}

#[test]
fn follower_kill_bonus_omits_masters_sets_kill_share() {
    // `0x5347DB`–`0x534828` (docs/re/fight.md, "Who is sent the experience";
    // `opensacred_rules::kills::Bonus::Master`): a follower's kill takes the master's items'
    // effect 843 and the follower's blue potions, of no sets; the hero's own kill adds the sets'
    // `kill_share()` (+0.06 on Bronze for set 43 at 5 / set 64 at 4).
    let mut holding = Holding::default();
    holding.0.sets.flags = opensacred_rules::set_bonuses::EXPERIENCED;
    holding.0.sets.factor = 1.0;
    assert!((holding.0.sets.kill_share() - 0.06).abs() < 1e-6);

    let hero_bonus = killers_bonus(Bonus::Hero, 1, Some(&holding), [0.0; 6], &[]);
    let master_bonus = killers_bonus(Bonus::Master, 1, Some(&holding), [0.0; 6], &[]);
    assert!((hero_bonus - 0.06).abs() < 1e-6, "hero_bonus={hero_bonus}");
    assert_eq!(master_bonus, 0.0, "master_bonus={master_bonus}");

    // Exercise `resolve` -> `death` end-to-end when the hero's follower lands the killing blow.
    let mut app = resolving();
    let world = app.world_mut();
    let base_combat = Combat(opensacred_rules::fight::Combat {
        attack: 100.0,
        defence: 10.0,
        damage: [[100.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 100.0,
        defence_base: 10.0,
    });
    let health = |current| Health {
        current,
        most: 500,
        level: 5,
    };
    let hero = hero_in(world);
    world
        .entity_mut(hero)
        .insert((base_combat, holding, health(500)));
    world.resource_mut::<Experience>().level = 5;
    let before = world.resource::<Experience>().points;
    let follower = world
        .spawn((
            base_combat,
            crate::followers::Follower::of(hero),
            health(500),
            GlobalTransform::default(),
        ))
        .id();
    let foe = world
        .spawn((
            base_combat,
            health(10),
            Worth([1_000, 0]),
            GlobalTransform::default(),
        ))
        .id();
    world.write_message(Hit {
        attacker: follower,
        target: foe,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([200.0, 0.0, 0.0, 0.0]),
        kind: Kind::Plain,
        word: Word::None,
        ward: false,
        object: false,
        weapon: None,
    });
    app.update();
    assert_eq!(app.world().get::<Health>(foe).unwrap().current, 0);
    let expected = u64::from(opensacred_rules::fight::experience_with(
        [1_000, 0],
        5,
        5,
        &opensacred_rules::fight::Rules::default(),
        (0.0, 0.0),
        Rank::Common,
    ));
    let earned = app.world().resource::<Experience>().points - before;
    assert_eq!(
        earned, expected,
        "follower kill must not add master's set kill_share (earned={earned}, expected={expected})"
    );
}

#[test]
fn set_28_ranged_defence_checks_held_ranged_weapon_and_struck_crossbow_or_musket() {
    use bevy::ecs::system::RunSystemOnce;

    let mut world = World::new();
    world.init_resource::<Rules>();
    world.insert_resource(
        crate::drops::Tables::of_items(&[(701, 5, 0), (702, 5, 0), (703, 5, 0)])
            .with_weapon_kinds(&[(701, 7), (702, 12), (703, 14)]),
    );
    let base_combat = Combat(opensacred_rules::fight::Combat {
        attack: 100.0,
        defence: 100.0,
        damage: [[10.0, 10.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 100.0,
        defence_base: 100.0,
    });
    let attacker = world.spawn_empty().id();
    let hero = world.spawn_empty().id();

    let weighed_defence = |world: &mut World,
                           attacker_ranged: bool,
                           hit_ranged: bool,
                           weapon: Option<u32>,
                           word: Word| {
        let worn = opensacred_rules::set_bonuses::Worn::of([(1, 28), (2, 28), (3, 28), (4, 28)]);
        let guarded = Holding(opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::stats(
                &worn,
                opensacred_rules::drops::Difficulty::Bronze,
                false,
            ),
            ..Default::default()
        });
        let mut mind =
            crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [0.0, 0.0], (5, 5));
        mind.ranged = attacker_ranged;
        let hit = Hit {
            attacker,
            target: hero,
            share: 1.0,
            ranged: hit_ranged,
            art: None,
            fixed: None,
            kind: Kind::Plain,
            word,
            ward: false,
            object: false,
            weapon,
        };
        world
            .run_system_once(move |around: Around| {
                let strike = Strike {
                    hit: &hit,
                    striker: Striker {
                        combat: &base_combat,
                        hero: false,
                        mind: Some(&mind),
                        from: Vec3::ZERO,
                        ranked: None,
                        follower: None,
                        holding: None,
                        arms: None,
                        saddle: None,
                        level: 1,
                        alive: true,
                        art: None,
                    },
                    struck: StruckOne {
                        combat: &base_combat,
                        at: Vec3::ZERO,
                        facing: Vec3::X,
                        on: None,
                        worth: None,
                        hero: true,
                        rank: None,
                        immortal: false,
                        mind: None,
                        holding: Some(&guarded),
                        arms: None,
                        seat: None,
                        downed: false,
                        knock_marks: KnockMarks::default(),
                        clip: None,
                        defends: false,
                        knock_held: false,
                        followed: false,
                        rises: false,
                        talks: false,
                        functions: false,
                        undead_marked: false,
                        name: 0,
                        level: 1,
                    },
                    side: Some(Side::Defender),
                    refused: false,
                };
                weigh(&strike, (base_combat.0, base_combat.0), &around, None)
                    .1
                    .defence
            })
            .expect("weigh runs")
    };

    let base = weighed_defence(&mut world, false, false, None, Word::None);
    // Melee/art hit by an attacker holding a ranged weapon (`0x54A2A0`) multiplies defence by 1.5.
    let ranged_attacker = weighed_defence(&mut world, true, false, None, Word::None);
    assert!((ranged_attacker - base * 1.5).abs() < 1e-4);
    // Crossbow (12) and musket (14) on `hit.weapon` pass `0x427E80` even after attacker swaps to melee.
    let crossbow = weighed_defence(&mut world, false, true, Some(702), Word::None);
    let musket = weighed_defence(&mut world, false, true, Some(703), Word::None);
    assert!((crossbow - base * 1.5).abs() < 1e-4);
    assert!((musket - base * 1.5).abs() < 1e-4);
    // Non-weapon ranged spit (`weapon: None`, unarmed) and mid-flight bow arrow (`kind 7`) after
    // attacker swaps to melee do NOT multiply defence.
    let spit = weighed_defence(&mut world, false, true, None, Word::None);
    let bow_after_swap = weighed_defence(&mut world, false, true, Some(701), Word::None);
    assert!((spit - base).abs() < 1e-4);
    assert!((bow_after_swap - base).abs() < 1e-4);
    // `Word::Tick` skips M11 even when attacker holds a ranged weapon (`0x56B6AA`).
    let tick = weighed_defence(&mut world, true, false, None, Word::Tick);
    assert!((tick - base).abs() < 1e-4);
}

#[test]
fn word_burn_meets_resistance_and_triggers_neither_poison_30_nor_effect_38() {
    let run = |word: Word, fixed: [f32; 4]| -> (u32, bool, bool) {
        let mut app = resolving();
        let world = app.world_mut();
        let hero = hero_in(world);
        let mut holds = opensacred_rules::fight::Holds::default();
        holds.sets.creature_flags = opensacred_rules::set_bonuses::MARKS_FOR_FIRE;
        world.entity_mut(hero).insert(Holding(holds));
        let target_combat = Combat(opensacred_rules::fight::Combat {
            attack: 100.0,
            defence: 10.0,
            damage: [[0.0; 2]; 4],
            resistance: [0.0, 20.0, 0.0, 10.0],
            damping: [0; 4],
            speed: 140.0,
            pace: 130.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: opensacred_rules::fight::CAST_SPEED,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 100.0,
            defence_base: 10.0,
        });
        let target = world
            .spawn((
                target_combat,
                Health {
                    current: 500,
                    most: 500,
                    level: 1,
                },
                GlobalTransform::default(),
            ))
            .id();
        world.write_message(Hit {
            attacker: hero,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some(fixed),
            kind: Kind::Plain,
            word,
            ward: false,
            object: false,
            weapon: None,
        });
        app.update();
        let damage = 500 - app.world().get::<Health>(target).unwrap().current;
        let has_38 = app
            .world()
            .get::<crate::effects::Effects>(target)
            .is_some_and(|e| {
                e.timed()
                    .iter()
                    .any(|t| t.effect.id == opensacred_rules::fight::SPARED_BY_FIRE)
            });
        let has_30 = app
            .world()
            .get::<crate::effects::Effects>(target)
            .is_some_and(|e| {
                e.timed()
                    .iter()
                    .any(|t| t.effect.id == opensacred_rules::fight::effects::SLOWS)
            });
        (damage, has_38, has_30)
    };

    // Fire hit exceeding fire resistance: Word::Burn meets resistance (< 100) and adds no effect 38,
    // whereas Word::None adds effect 38 and Word::Tick bypasses resistance (100).
    let (burn_fire, burn_38, _) = run(Word::Burn, [0.0, 100.0, 0.0, 0.0]);
    let (plain_fire, plain_38, _) = run(Word::None, [0.0, 100.0, 0.0, 0.0]);
    let (tick_fire, tick_38, _) = run(Word::Tick, [0.0, 100.0, 0.0, 0.0]);
    assert!(
        burn_fire < tick_fire,
        "Word::Burn must meet fire resistance"
    );
    assert_eq!(burn_fire, plain_fire);
    assert!(!burn_38, "Word::Burn must not add effect 38");
    assert!(!tick_38, "Word::Tick must not add effect 38");
    assert!(plain_38, "Word::None must add effect 38");

    // Poison hit with poison_dmg - poison_res = 120 > 99 (deterministic): Word::Burn adds no poison 30.
    let (burn_poison, _, burn_30) = run(Word::Burn, [0.0, 0.0, 0.0, 130.0]);
    let (plain_poison, _, plain_30) = run(Word::None, [0.0, 0.0, 0.0, 130.0]);
    assert_eq!(burn_poison, plain_poison);
    assert!(!burn_30, "Word::Burn must not add poison 30");
    assert!(plain_30, "Word::None must add poison 30");
}

#[test]
fn set_blow_carries_struck_daemons_weapon_magic_multiplier() {
    let run = |target_hero_kind: Option<u32>, npc_creature: u32| -> f32 {
        let mut app = resolving();
        if let Some(kind) = target_hero_kind {
            app.world_mut().insert_resource(crate::arts::HeroArts {
                kind,
                ..Default::default()
            });
        }
        let world = app.world_mut();
        let mut holds = opensacred_rules::fight::Holds::default();
        holds.sets.flags = opensacred_rules::set_bonuses::BOLTS;
        let plain = opensacred_rules::fight::Combat {
            attack: 100.0,
            defence: 10.0,
            damage: [[10.0, 10.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            resistance: [0.0; 4],
            damping: [0; 4],
            speed: 140.0,
            pace: 130.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: opensacred_rules::fight::CAST_SPEED,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 100.0,
            defence_base: 10.0,
        };
        let attacker = world
            .spawn((
                Combat(plain),
                Holding(holds),
                Health {
                    current: 500,
                    most: 500,
                    level: 10,
                },
                GlobalTransform::default(),
            ))
            .id();
        let mut struck_combat = plain;
        struck_combat.multipliers[2] = 2.5;
        let target = if target_hero_kind.is_some() {
            world
                .spawn((
                    Body::standing(),
                    Combat(struck_combat),
                    Health {
                        current: 500,
                        most: 500,
                        level: 10,
                    },
                    GlobalTransform::default(),
                ))
                .id()
        } else {
            world
                .spawn((
                    crate::ai::Mind::new(
                        Vec3::ZERO,
                        0,
                        (false, false),
                        None,
                        [0.0, 0.0],
                        (npc_creature, 5),
                    ),
                    Combat(struck_combat),
                    Health {
                        current: 500,
                        most: 500,
                        level: 10,
                    },
                    GlobalTransform::default(),
                ))
                .id()
        };
        world.write_message(Hit {
            attacker,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([10.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
        app.update();
        let blows: Vec<SetBlow> = app
            .world_mut()
            .resource_mut::<Messages<SetBlow>>()
            .drain()
            .collect();
        assert_eq!(blows.len(), 1);
        blows[0].daemon_magic
    };

    assert_eq!(run(None, 9), 2.5, "struck NPC Daemon uses multipliers[2]");
    assert_eq!(run(None, 5), 1.0, "struck non-Daemon NPC uses 1.0");
    assert_eq!(
        run(Some(9), 0),
        2.5,
        "struck hero Daemon uses multipliers[2]"
    );
    assert_eq!(run(Some(1), 0), 1.0, "struck non-Daemon hero uses 1.0");
}

#[test]
fn carry_applies_effect_38_formulas_discards_same_source_and_merges_other_source() {
    let mut app = resolving();
    let world = app.world_mut();
    let mut holds = opensacred_rules::fight::Holds::default();
    holds.sets.creature_flags = opensacred_rules::set_bonuses::MARKS_FOR_FIRE;
    let plain_combat = |fire_res| {
        Combat(opensacred_rules::fight::Combat {
            attack: 100.0,
            defence: 10.0,
            damage: [[0.0; 2]; 4],
            resistance: [0.0, fire_res, 0.0, 0.0],
            damping: [0; 4],
            speed: 140.0,
            pace: 130.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: opensacred_rules::fight::CAST_SPEED,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 100.0,
            defence_base: 10.0,
        })
    };
    let attacker_a = world
        .spawn((
            Body::standing(),
            Holding(holds.clone()),
            plain_combat(0.0),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            GlobalTransform::default(),
        ))
        .id();
    let attacker_b = world
        .spawn((
            Holding(holds),
            plain_combat(0.0),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            GlobalTransform::default(),
        ))
        .id();
    let target = world
        .spawn((
            plain_combat(10.0),
            Health {
                current: 500,
                most: 500,
                level: 1,
            },
            GlobalTransform::default(),
        ))
        .id();

    let strike = |world: &mut World, attacker: Entity, fire: f32| {
        world.write_message(Hit {
            attacker,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some([0.0, fire, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    };

    // First strike from attacker_a: fire 40 vs res 10 -> r = 4.0, whole = 20, art = 4, seconds = 4.0.
    strike(app.world_mut(), attacker_a, 40.0);
    app.update();
    let first = app
        .world()
        .get::<crate::effects::Effects>(target)
        .unwrap()
        .timed()[0];
    assert_eq!(first.effect.id, opensacred_rules::fight::SPARED_BY_FIRE);
    assert_eq!((first.effect.whole, first.effect.art), (20, 4));
    assert!((first.left - 4.0).abs() < 1e-4);
    assert!(first.effect.value > 0.0);
    assert_eq!(first.source, Some(attacker_a));

    // Same source with huge fire (300 -> 20 s) is discarded without refreshing seconds or value.
    strike(app.world_mut(), attacker_a, 300.0);
    app.update();
    let after_same = app
        .world()
        .get::<crate::effects::Effects>(target)
        .unwrap()
        .timed()[0];
    assert_eq!(after_same, first);

    // Different source with larger dose (fire 160 vs res 10 -> r = 16 -> 18 s) merges into one entry.
    strike(app.world_mut(), attacker_b, 160.0);
    app.update();
    let timed = app
        .world()
        .get::<crate::effects::Effects>(target)
        .unwrap()
        .timed();
    assert_eq!(timed.len(), 1);
    assert_eq!(timed[0].source, Some(attacker_b));
    assert!((timed[0].left - 18.0).abs() < 1e-4);
    assert!(timed[0].effect.value > first.effect.value);
}

#[test]
fn death_records_unweighed_hero_combat_custom_name_and_skips_creature_zero() {
    use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};
    use opensacred_data::text::sacred_hash;
    use opensacred_rules::drops::Difficulty;

    let balance = Balance {
        variables: vec![
            BalanceVariable {
                name: "BaseOffLevel".to_owned(),
                offset: 0,
                value: BalanceValue::I32s(vec![1, 3, 5, 8, 8, 0]),
            },
            BalanceVariable {
                name: "OffLevelProz".to_owned(),
                offset: 0,
                value: BalanceValue::I32s(vec![9, 14, 20, 25, 25, 0]),
            },
        ],
        ..Balance::default()
    };
    let silver = opensacred_rules::fight::Rules::at(Some(&balance), Difficulty::Silver);
    assert_eq!(silver.on_bronze(5), 4);

    let mut app = resolving();
    app.insert_resource(Rules(silver.clone()))
        .init_resource::<crate::statistics::Tally>()
        .init_resource::<crate::statistics::Kills>();

    let hero_combat = opensacred_rules::fight::Combat {
        attack: 200.0,
        defence: 120.0,
        damage: [[100.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 200.0,
        defence_base: 120.0,
    };
    let foe_combat = opensacred_rules::fight::Combat {
        attack: 120.0,
        defence: 200.0,
        ..hero_combat
    };

    let world = app.world_mut();
    let hero = world
        .spawn((
            Body::standing(),
            Combat(hero_combat),
            Health {
                current: 500,
                most: 500,
                level: 1,
            },
            GlobalTransform::from_xyz(0.0, 0.0, 0.0),
        ))
        .id();
    // Placed 800 units away so a ranged strike weighs `attacker.attack` down via `range_factor`,
    // proving `death` records unweighed `striker.combat.0` instead of strike-weighed `attacker`.
    let far = GlobalTransform::from_xyz(800.0, 0.0, 0.0);
    let boss = world
        .spawn((
            crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [0.0, 0.0], (76, 5)),
            crate::npcs::ScriptName("res:BOSS_CUSTOM".to_owned()),
            crate::npcs::Called(sacred_hash(b"FALLBACK_CALLED")),
            Combat(foe_combat),
            Health {
                current: 10,
                most: 10,
                level: 5,
            },
            far,
        ))
        .id();
    let called = world
        .spawn((
            crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [0.0, 0.0], (40, 5)),
            crate::npcs::Called(sacred_hash(b"CALLED_FOE")),
            Combat(foe_combat),
            Health {
                current: 10,
                most: 10,
                level: 5,
            },
            far,
        ))
        .id();
    // Target with no `Mind` (creature type 0) must not be written into `Kills`.
    let no_mind = world
        .spawn((
            Combat(foe_combat),
            Health {
                current: 10,
                most: 10,
                level: 5,
            },
            far,
        ))
        .id();

    for target in [boss, called, no_mind] {
        world.write_message(Hit {
            attacker: hero,
            target,
            share: 1.0,
            ranged: true,
            art: None,
            fixed: Some([100.0, 0.0, 0.0, 0.0]),
            kind: Kind::Plain,
            word: Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
    app.update();

    let kills = app.world().resource::<crate::statistics::Kills>();
    let latest: Vec<_> = kills.latest().copied().collect();
    assert_eq!(latest.len(), 2, "creature 0 target must be skipped");
    assert_eq!(latest[0].creature, 40);
    assert_eq!(latest[0].name, sacred_hash(b"CALLED_FOE"));
    assert_eq!(latest[0].level, 4);
    assert_eq!(latest[1].creature, 76);
    assert_eq!(latest[1].name, sacred_hash(b"BOSS_CUSTOM"));
    assert_eq!(latest[1].level, 4);

    let [aw, vw] = silver.getters(Rank::Common);
    let expected_foe_defence = (foe_combat.defence * vw).trunc();
    let expected_foe_attack = (foe_combat.attack * aw).trunc();
    let unweighed_hit = crate::statistics::chance(hero_combat.attack, expected_foe_defence);
    let weighed_attack = hero_combat.attack * range_factor(800.0, &silver);
    let weighed_hit = crate::statistics::chance(weighed_attack, expected_foe_defence);
    assert_ne!(
        unweighed_hit, weighed_hit,
        "test setup must separate weighed and unweighed hit chances"
    );
    let frequent = kills.frequent();
    let boss_kind = frequent
        .iter()
        .find(|&&(creature, _)| creature == 76)
        .map(|&(_, kind)| kind)
        .expect("creature 76 recorded");
    assert_eq!(boss_kind.level, 4);
    assert_eq!(boss_kind.hit, unweighed_hit);
    assert_eq!(
        boss_kind.its_hit,
        crate::statistics::chance(expected_foe_attack, hero_combat.defence)
    );
}

#[test]
fn level_up_records_pre_level_up_combat_into_history() {
    let rules = opensacred_rules::fight::Rules::default();
    let base = opensacred_rules::fight::Base {
        attributes: [30, 20, 20, 25, 10, 10],
        ..opensacred_rules::fight::Base::default()
    };
    let mut c1 = opensacred_rules::fight::combat(&base, 1, Holds::default(), &[], &rules);
    c1.damage = [[12.0, 16.0], [0.0; 2], [0.0; 2], [0.0; 2]];
    c1.resistance = [4.0, 5.0, 6.0, 7.0];

    let mut pack = crate::pickup::Pack::default();
    pack.gold = 42;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::sfx::Play>()
        .insert_resource(Rules(rules.clone()))
        .init_resource::<Experience>()
        .init_resource::<crate::statistics::History>()
        .insert_resource(pack)
        .add_systems(
            Update,
            (
                |mut experience: ResMut<Experience>| {
                    if experience.level == 1 {
                        experience.level = 3;
                    }
                },
                level_up,
            )
                .chain(),
        );
    let hero = app
        .world_mut()
        .spawn((
            Body::standing(),
            Base(base),
            Combat(c1),
            Health {
                current: 50,
                most: 50,
                level: 1,
            },
            Regenerates(opensacred_rules::fight::Regenerates::new(0.0)),
        ))
        .id();

    app.update();

    let c2 = app.world().get::<Combat>(hero).unwrap().0;
    assert_ne!(
        (c2.damage, c2.resistance),
        (c1.damage, c1.resistance),
        "level_up must recompute combat values"
    );
    let expected_pre = crate::statistics::LevelRecord::of(c1.damage, c1.resistance, 42, 1.0);
    let now = crate::statistics::LevelRecord::of(c2.damage, c2.resistance, 42, 1.0);
    assert_ne!(expected_pre, now);
    let points = app
        .world()
        .resource::<crate::statistics::History>()
        .points(now);
    assert_eq!(points, [expected_pre, expected_pre, now]);
}

#[test]
fn split_place_searches_around_the_struck_creature_and_skips_own_and_blocked_cells() {
    use opensacred_rules::{fight::split, minds::Spot};

    let heights = crate::terrain::Heights::row(&[]);
    let struck = Entity::from_bits(10);
    let blocker = Entity::from_bits(11);
    let at = Vec3::new(10.5 * crate::iso::CELL, 7.5, 10.5 * crate::iso::CELL);
    let facing = Vec3::new(1.0, 0.0, -1.0);
    let size = opensacred_rules::minds::SIZE;
    let heading = split::screen_heading(Spot::new(facing.x, facing.z));
    let reach = opensacred_rules::minds::reach_f32(size, size);
    let mut tried = split::places(Spot::new(at.x, at.z), heading, reach);
    let first = tried.next().unwrap();
    let second = tried.next().unwrap();
    let first_cell = crate::paths::cell_of(first.x, first.y);
    let second_cell = crate::paths::cell_of(second.x, second.y);
    assert_ne!(first_cell, second_cell);

    // Unblocked: picks the first candidate beside the struck creature and keeps its height.
    let mut crowd = crate::crowd::Crowd::default();
    let placed = split_place(struck, (at, facing, size, None), (&heights, &crowd))
        .expect("open ground beside struck creature");
    assert_eq!(placed, Vec3::new(first.x, at.y, first.y));

    // Blocking the first candidate cell advances to the second candidate beside the struck creature.
    crowd.add(first_cell, blocker, crate::crowd::InTheWay::of(0, 0, None));
    let next = split_place(struck, (at, facing, size, None), (&heights, &crowd))
        .expect("second candidate beside struck creature");
    assert_eq!(next, Vec3::new(second.x, at.y, second.y));

    // A small reach that lands inside the struck creature's own cell is skipped (never stacked on own cell).
    let tiny = split_place(struck, (at, facing, 10, None), (&heights, &crowd));
    assert_eq!(
        tiny, None,
        "points that stay inside the struck creature's own cell must be rejected"
    );
}

#[test]
fn split_place_uses_the_struck_creatures_building_floor() {
    let heights = crate::terrain::Heights::built_house();
    let crowd = crate::crowd::Crowd::default();
    let struck = Entity::from_bits(20);
    let floor = Some((0, 0, 1));
    // Cell (5, 5) lies inside floor 1 of `Heights::built_house()` (`(4..=7, 4..=7)`).
    let at = Vec3::new(5.5 * crate::iso::CELL, 12.0, 5.5 * crate::iso::CELL);
    let placed = split_place(struck, (at, Vec3::X, 70, floor), (&heights, &crowd))
        .expect("walkable neighbour on floor 1");
    let cell = crate::paths::cell_of(placed.x, placed.z);
    assert_ne!(cell, (5, 5));
    assert!(
        heights.walkable_on(cell, floor),
        "chosen cell {cell:?} must be walkable on the struck creature's floor"
    );
    assert_eq!(placed.y, at.y);
}

#[test]
fn ranged_split_checks_room_beside_the_struck_creature_not_the_hero() {
    use opensacred_data::world::{Cell, SIDE, Sector};

    fn make_sector(walkable: impl Fn(usize, usize) -> bool) -> crate::terrain::Heights {
        let cells = (0..SIDE * SIDE)
            .map(|i| {
                let (x, y) = (i % SIDE, i / SIDE);
                Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: if walkable(x, y) { 0x40 } else { 0xD1 },
                }
            })
            .collect();
        let mut heights = crate::terrain::Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    let run = |heights: crate::terrain::Heights| -> u32 {
        let mut app = resolving();
        app.insert_resource(heights)
            .insert_resource(crate::crowd::Crowd::default());
        let world = app.world_mut();
        // Hero stands at cell (5, 5) wearing bonus 846 at 101% so `splits` always succeeds.
        let holding = Holding(opensacred_rules::fight::Holds {
            items: vec![item_of((0, opensacred_rules::fight::split::SPLIT, 101))],
            ..Default::default()
        });
        let hero_pos = Vec3::new(5.5 * crate::iso::CELL, 0.0, 5.5 * crate::iso::CELL);
        let hero = world
            .spawn((
                Body::standing(),
                fighter(200.0, 10.0, 20.0),
                holding,
                GlobalTransform::from_translation(hero_pos),
            ))
            .id();
        // Struck goblin stands at cell (18, 18), within `SENT_WITHIN` but far from the hero.
        let foe_pos = Vec3::new(18.5 * crate::iso::CELL, 0.0, 18.5 * crate::iso::CELL);
        let mut mind =
            crate::ai::Mind::new(foe_pos, 0x1, (false, false), None, [70.0, 180.0], (76, 8));
        mind.side = 8;
        let foe = world
            .spawn((
                fighter(200.0, 10.0, 20.0),
                Health {
                    current: 1_000,
                    most: 1_000,
                    level: 1,
                },
                mind,
                crate::crowd::InTheWay::of(0, 0, None),
                GlobalTransform::from_translation(foe_pos),
            ))
            .id();
        let mut hit = hit_of(hero, foe, Some([10.0, 0.0, 0.0, 0.0]));
        hit.ranged = true;
        world.write_message(hit);
        app.update();
        app.world().get::<Health>(foe).unwrap().current
    };

    // Only the struck creature's side (x >= 12) is walkable; hero's side (x < 12) is blocked:
    // split MUST trigger and halve the struck creature's health before damage falls.
    let hp_foe_open = run(make_sector(|x, _| x >= 12));
    assert!(
        hp_foe_open <= 501,
        "split must trigger when room exists beside the struck creature (hp={hp_foe_open})"
    );

    // Only the hero's side (x < 12) is walkable; struck creature's side (x >= 12) is blocked:
    // split must NOT trigger even though open cells surround the hero.
    let hp_hero_open = run(make_sector(|x, _| x < 12));
    assert!(
        hp_hero_open > 900,
        "split must not place beside the hero when the struck creature has no room (hp={hp_hero_open})"
    );
}

#[test]
fn melee_disarming_throws_hand_without_minus_one_penalty_and_skips_protected_targets() {
    use opensacred_rules::equipment::{LEFT_HAND, RIGHT_HAND};
    const WEAPON: u8 = 5;

    // Build minimal drop tables containing weapon item 1711 so `drops::throw_disarmed` spawns it.
    let item_1711 = opensacred_data::tables::Item {
        slot: 1711,
        kind: 0,
        class: 0,
        subclass: 0,
        name: "sword".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0; 8],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let make_tables = || {
        crate::drops::Tables::of_items(&[(1711, WEAPON, 0)])
            .with_catalogue(std::slice::from_ref(&item_1711))
    };

    let make_app = |drop_tables: crate::drops::Tables| {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .init_asset::<Image>()
            .init_resource::<Rules>()
            .init_resource::<Experience>()
            .insert_resource(Dice(Rng::of(1, 2, 3)))
            .insert_resource(crate::drops::Dice(Rng::of(4, 5, 6)))
            .insert_resource(drop_tables)
            .add_message::<Hit>()
            .add_message::<Kill>()
            .add_message::<Struck>()
            .add_message::<SetBlow>()
            .add_message::<crate::voices::Speak>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<crate::drops::PileFromHit>()
            .add_message::<crate::remarks::Remark>()
            .add_systems(Update, resolve);
        app
    };

    // 1. Hero with high Disarming (skill 23 = 91 -> 9999/10000) hits a living armed goblin:
    //    throws hand weapon without `disarmed: true` penalty and queues `DisarmRecovery`.
    let mut app = make_app(make_tables());
    let mut hero_base = opensacred_rules::fight::Base::default();
    hero_base.skills[0] = opensacred_rules::fight::DISARMING_SKILL;
    hero_base.levels[0] = 91;
    let hero = app
        .world_mut()
        .spawn((
            Body::standing(),
            Base(hero_base),
            fighter(500.0, 10.0, 10.0),
            GlobalTransform::IDENTITY,
        ))
        .id();
    let foe_arms = crate::npcs::Arms::for_test(
        opensacred_rules::fight::Base::default(),
        &[(1711, WEAPON, None)],
        &[],
    );
    let mut foe_mind = crate::ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 180.0],
        (76, 8),
    );
    foe_mind.side = 8;
    let foe = app
        .world_mut()
        .spawn((
            fighter(10.0, 1.0, 5.0),
            Health {
                current: 500,
                most: 500,
                level: 1,
            },
            foe_mind,
            foe_arms.clone(),
            GlobalTransform::IDENTITY,
        ))
        .id();
    app.world_mut().write_message(hit_of(hero, foe, None));
    app.update();

    let rearm = app
        .world()
        .get::<crate::npcs::Rearms>(foe)
        .expect("melee disarm queues Rearms on target");
    assert!(
        !rearm.is_disarmed_penalty(),
        "explicit-slot melee disarm must skip fight::disarmed -1 multipliers"
    );
    let recovery = app
        .world()
        .get::<crate::ai::DisarmRecovery>(foe)
        .expect("living target gets 2 s DisarmRecovery");
    assert!((recovery.delay - opensacred_rules::minds::DISARM_RECOVERY_DELAY).abs() < 1e-6);
    assert!(
        app.world()
            .get::<crate::drops::Lying>(recovery.item)
            .is_some()
    );

    // 2. Direct `throw_hand` refuses heroes, followers, and `RisesAgain` creatures.
    let mut world = World::new();
    world.insert_resource(crate::drops::Dice(Rng::of(7, 8, 9)));
    world.insert_resource(make_tables());
    let hero_ent = world
        .spawn((
            Body::standing(),
            foe_arms.clone(),
            GlobalTransform::IDENTITY,
        ))
        .id();
    let follower_ent = world
        .spawn((
            crate::followers::Follower::of(hero_ent),
            foe_arms.clone(),
            GlobalTransform::IDENTITY,
        ))
        .id();
    let rises_ent = world
        .spawn((crate::npcs::RisesAgain, foe_arms, GlobalTransform::IDENTITY))
        .id();
    for protected in [hero_ent, follower_ent, rises_ent] {
        assert_eq!(
            crate::npcs::throw_hand(&mut world, protected, RIGHT_HAND),
            None
        );
        assert_eq!(
            crate::npcs::throw_hand(&mut world, protected, LEFT_HAND),
            None
        );
        assert!(world.get::<crate::npcs::Rearms>(protected).is_none());
    }
}
