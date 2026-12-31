//! The entity of an NPC or an object spawned of its placement ([`spawn`]): its model on its cell and
//! level, an object's at its drawn position, turned to its heading, its health ([`most_health`],
//! [`health_kept`]) and its item's texture ([`load_texture`]).
//!
//! A position's third number selects a building floor on building cells (ground bit 0,
//! `0x5FBA40`, `0x5FCCB0`, `0x634EC0`; docs/re/drawing.md, "Buildings: masks and layers") and
//! ground otherwise: an object or NPC on a building's floor shows with its building's state
//! (`buildings::Layered`).
//! A chest, a barrel or a book stand takes its cell, which the creatures go round
//! (`terrain::Heights::occupy`, docs/re/movement.md, "The objects in the way").

use super::*;
use crate::fixed_step::LoadTracked as _;

/// The point `height` units of the models' height over the point `spot` of the ground at height
/// 0, as the original puts an object of a script's height (the record's tag `0x7E`): the record's
/// point taken into its models' space on the plane of height 0, the height its third coordinate
/// (`0x489045`, `0x6239C0`, `0x623940`), which its view raises by
/// [`iso::PIXELS_PER_MODEL_HEIGHT`] pixels a unit, with no ground under it added (`0x5A5AE2`).
pub(super) fn raised(spot: Vec2, height: f32) -> Vec3 {
    Vec3::new(
        spot.x,
        iso::height(height * iso::PIXELS_PER_MODEL_HEIGHT),
        spot.y,
    )
}

/// `items.pak` FX type range (`TYPE_FX_*`) excluded from `0x5FCCB0`'s ground building-mass lift
/// onto floor 1 (`0x5FCEE9`–`0x5FCF5E`; docs/re/movement.md, "Changing layers").
pub(super) const FX_NO_LIFT: std::ops::RangeInclusive<u32> = 0x300..=0x39C;

/// Horse class rows from `Balance.bin` tail table 4 (`HorseData:`), each `(class_id, [7 words])`.
pub(super) type HorseRows = [(u32, [u32; 7])];

/// Resolves a placement's standing [`Level`] (`0x5FBA40`, `0x5FCCB0`, `0x5FCEE9`–`0x5FCF5E`;
/// docs/re/movement.md, "Changing layers"; docs/re/drawing.md, "Buildings: masks and layers"):
/// its requested building floor when the cell belongs to a building having that floor, or floor 1
/// when lifted off a building's mass (nibble 1 or 2) outside [`FX_NO_LIFT`].
pub(super) fn placement_level(placement: &Placement, heights: &Heights) -> Level {
    let (x, y) = placement.cell;
    let (Ok(cx), Ok(cy)) = (i32::try_from(x), i32::try_from(y)) else {
        return None;
    };
    if let Ok(floor) = usize::try_from(placement.layer)
        && floor > 0
    {
        heights.on_floor((cx, cy), floor)
    } else if placement.layer == 0 && !FX_NO_LIFT.contains(&placement.creature.0) {
        heights.lifted_onto((cx, cy))
    } else {
        None
    }
}

/// Spawns the NPC or the object of `placement`: its model on its cell and level, an object's at
/// its drawn position (`model_position`), turned to its heading, with its texture, its items
/// (docs/decisions/spawning.md, "Held items count from the making"), its shadow, its clips, its
/// walk and its place in the others' way. An object that has no model (an effect, a piece of the
/// Pong, a summoning, an element of the forge, a dwarves' magic, a prison, a sound's loop) is
/// spawned as its own component at its point instead.
pub(super) fn spawn(
    commands: &mut Commands,
    placement: &Placement,
    heights: &Heights,
    states: &buildings::Buildings,
    assets: &AssetServer,
    // The creature's level, the balance's values of its fight, the templates and quality-pass
    // tables of the items' values, and the horse data rows (`Balance.bin` tail table 4, #6143).
    (grade, rules, (templates, sockets), horses): (
        u32,
        &fight::Rules,
        (&fight::Templates, &opensacred_rules::drops::Sockets),
        &HorseRows,
    ),
) -> Entity {
    let (x, y) = placement.cell;
    let mut position = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
    // On a building's floor only when the ground cell belongs to a building with that floor, or
    // lifted from floor 0 onto floor 1 off a building's mass (`0x5FBA40`, `0x5FCCB0`).
    let level = placement_level(placement, heights);
    position.y = heights
        .standing(position.x, position.z, level)
        .unwrap_or(0.0);
    // In its layer of the building whose floor or cell it is on, if any.
    let layered = buildings::Layered::at(heights, position.x, position.z, level);
    // Its model where its record draws it, an object's where its `0x20` shows.
    let model = model_position(position, placement.drawn);
    let off = Vec2::new(model.x - position.x, model.z - position.z).length();
    if off > 0.0 {
        bevy::log::debug!(
            "npcs: {} of cell {x},{y} drawn at {:.0},{:.0}, {off:.0} from its cell's centre",
            placement.model,
            model.x,
            model.z,
        );
    }
    // A placed object's point on the plane of height 0: its record's, else its cell's centre.
    let spot = placement
        .drawn
        .unwrap_or_else(|| Vec2::new(position.x, position.z));
    if let Some((variant, height, over)) = placement.fx {
        return crate::fx::spawn(
            commands,
            (variant, level, over),
            raised(spot, height),
            (layered, layered.visibility(states)),
        );
    }
    if let Some((piece, height)) = placement.pong {
        return commands
            .spawn((
                piece,
                arrows::Size(placement.size),
                Transform::from_translation(raised(spot, height)),
                layered,
                layered.visibility(states),
            ))
            .id();
    }
    if let Some((variant, height)) = placement.summon {
        return commands
            .spawn((
                crate::summonings::Summon(variant),
                Transform::from_translation(raised(spot, height)),
                layered,
                layered.visibility(states),
            ))
            .id();
    }
    if let Some((variant, height)) = placement.forge {
        return commands
            .spawn((
                crate::forge_elements::Element {
                    variant,
                    name: placement.key.clone(),
                },
                Transform::from_translation(raised(spot, height)),
                layered,
                layered.visibility(states),
            ))
            .id();
    }
    if let Some((kind, height)) = placement.scripted {
        let mut made = commands.spawn((
            Transform::from_translation(raised(spot, height)),
            layered,
            layered.visibility(states),
        ));
        if kind == script_traps::FIELD {
            made.insert(crate::pill_fields::Field);
        } else if kind == script_traps::FENCES {
            made.insert(crate::laser_fences::Maker);
        } else if kind == opensacred_rules::shaddar::SLAVE {
            made.insert(crate::shaddar_slaves::Slave);
        } else if kind == opensacred_rules::zhadum::ZHADUM {
            made.insert(crate::zhadums::Zhadum);
        } else if kind == opensacred_rules::particles::BIG_DEMON_ILLUSION {
            made.insert(crate::demon_illusions::Illusion);
        } else if crate::underworld_glyphs::Underworld::is(kind) {
            made.insert(crate::underworld_glyphs::Underworld {
                kind,
                name: placement.key.clone(),
            });
        } else {
            made.insert(crate::hell_gates::Gate {
                kind,
                name: placement.key.clone(),
            });
        }
        return made.id();
    }
    if let Some((variant, height)) = placement.dwarf_magic {
        return commands
            .spawn((
                crate::dwarf_magics::Magic(variant),
                Transform::from_translation(raised(spot, height)),
                layered,
                layered.visibility(states),
            ))
            .id();
    }
    if let Some((kind, height)) = placement.prison {
        let mut made = commands.spawn((
            Transform::from_translation(raised(spot, height)),
            layered,
            layered.visibility(states),
        ));
        if kind == BUBBLE_PRISON {
            made.insert(crate::bubble_prisons::Bubble);
        } else {
            made.insert(crate::prisons::Prison);
        }
        return made.id();
    }
    if let Some((sound, kind)) = placement.fx_loop {
        let mut made = commands.spawn((
            crate::fx_loops::FxLoop(sound),
            Transform::from_translation(raised(spot, placement.fx_loop_height)),
            layered,
            layered.visibility(states),
        ));
        if let Some(gate) = crate::stargates::Gate::of(kind) {
            made.insert(gate);
        }
        if let Some(stone) = crate::element_stones::Stone::of(kind) {
            made.insert(stone);
        }
        return made.id();
    }
    let mut entity = commands.spawn((
        models::scene(assets, &placement.model),
        crate::model_effects::ItemType(placement.creature.0),
        Transform::from_translation(model)
            .with_rotation(hero::facing(heading(placement.heading)))
            .with_scale(Vec3::splat(iso::MODEL_SCALE)),
        models::Ordered::default(),
        layered,
        layered.visibility(states),
    ));
    if let Some(texture) = &placement.texture {
        entity.insert(Retexture(load_texture(assets, texture)));
    }
    if !placement.equipment.is_empty() {
        entity.insert(equipment(assets, &placement.equipment));
    }
    // A vision, of its type or a script's mark (#2519, #3064).
    let vision = !placement.object
        && (placement.vision || opensacred_rules::spells::VISIONS.contains(&placement.creature.0));
    if vision {
        envision(entity.reborrow(), placement.creature.0);
    }
    if placement.casts {
        entity.insert(shadows::Casts);
    }
    if placement.object {
        entity.insert(Object {
            at: position,
            level,
        });
        if placement.blocks {
            entity.insert(crowd::InTheWay::object(level));
        }
        // An item's under a liquid's surface in a liquid cell, as a drop's (#3065).
        if placement.sinks {
            entity.insert(models::Sinks);
        }
        if placement.door {
            entity.insert(Door {
                kind: placement.creature.0,
                gltf: assets.load_tracked(placement.model.clone()),
                clips: None,
                player: None,
                open: false,
                trigger: placement.trigger.clone(),
                along: {
                    let along = heading(placement.heading);
                    Vec2::new(along.x, along.z)
                },
            });
        }
    } else {
        let (creature, record_flags, word) = placement.creature;
        // Its home, where a `SetNPCState` gives one, else where it is made.
        let home = placement.home.map_or(position, |(hx, hy)| {
            iso::ground(hx as f32 + 0.5, hy as f32 + 0.5)
        });
        let mut mind = ai::Mind::new(
            home,
            word,
            placement.made,
            placement.group,
            placement.speed,
            (creature, placement.class),
        );
        mind.first_update(
            placement.side,
            (placement.dialogue, placement.trades != 0, placement.kept),
        );
        mind.spell = placement.spell;
        if placement.unmarked {
            mind.unmark();
        }
        mind.fun = placement.clips.fun_slots;
        if let Some(name) = &placement.quest_weapon {
            entity.insert(fight::QuestWeapon(name.clone()));
        }
        mind.woman = placement.woman;
        if placement.trades != 0 {
            entity.insert(Trades(placement.trades));
        }
        if let Some(hire) = placement.hire {
            entity.insert(crate::followers::Hired(hire));
        }
        if placement.rises {
            entity.insert(RisesAgain);
        }
        if let Some(called) = placement.called {
            entity.insert(Called(called));
        }
        // `CreateNPC` wakes its creature of the flags' bit 0 as it makes it, its sight running
        // where it sees the hero (`0x483A03`, #3149).
        if placement.made.1 && word & 0x1 != 0 {
            entity.insert(crate::ai::Woken);
        }
        // `CreateNPC` puts its creature where it stands, its next step tested (`0x48319E`).
        if placement.made.1 {
            entity.insert(JustPlaced);
        }
        if placement.emerges {
            mind.thinks.emerges();
            // In its glow as it emerges (`0x483311`, the event `0x109` of the state 13, #3074).
            entity.insert((
                ScriptClip::emerging(),
                crate::skins::Asked(
                    crate::skins::Overlay::Emerging,
                    crate::skins::EMERGING_SECONDS,
                ),
            ));
        }
        // The category `0x20`'s (`minds::STILL_CATEGORY`), which takes no behaviour and draws
        // under the water too (`0x434070`).
        mind.still = placement.still;
        if placement.still {
            entity.insert((Still, models::Sinks));
        }
        bevy::log::debug!(
            "npcs: {} is a {creature} of the flags {word:#x}, {:#x} after its first update, side \
             {}, group {:?}",
            entity.id(),
            mind.flags,
            mind.side,
            mind.group
        );
        mind.level = grade;
        mind.ranged = placement.ranged;
        mind.armed = placement.held != 0;
        mind.big = record_flags & crowd::BIG != 0;
        mind.flies = record_flags & opensacred_rules::ways::FLIES != 0;
        let skills = fight::skills(&placement.base, grade, placement.plain);
        if let Some(name) = &placement.name {
            entity.insert(ScriptName(name.clone()));
        }
        if !placement.on_death.is_empty() {
            entity.insert(OnDeath(placement.on_death.clone()));
        }
        if let Some(talk) = &placement.talk {
            entity.insert(Talk(talk.clone()));
        }
        // Its attack, defence, damage and resistances with the values of its items, made at its
        // level (`0x5D5080`), the same each time it is made (docs/decisions/spawning.md, "Sectors'
        // creatures kept and seeded"), its hits' share, and its regeneration.
        let mut dice = spawning::Rng::of(x, y, usize::try_from(creature).unwrap_or(0));
        // A creature hostile to the hero hardened on platinum and niobium (`0x5796A0`, #1125).
        // A vision fights by its mark's values (#4550); a horse seeds `+0x40` from its `HorseData`
        // row (`0x579A31`–`0x579AD1`).
        let horse_pace = (placement.class == HORSES_CLASS)
            .then(|| {
                let class = opensacred_rules::horses::class(placement.horse_class);
                opensacred_rules::horses::Row::of(horses, class).pace
            })
            .filter(|&pace| pace > 0);
        let base = fight::Base(opensacred_rules::fight::Base {
            hardened: rules.hardened(minds::hostile_to_heroes(placement.side, creature)),
            vision,
            horse_pace,
            ..placement.base.0
        });
        // A fill's black rider's weapon at its level brought to bronze's scale, on the run's
        // difficulty, which the item maker reads itself (`0x5522D0` at `0x47EAFE`, `0x182EE44`
        // at `0x5D55A3`, #4322); a riding one of a save older than its mark by its ride.
        // Any other `FillSector` creature's items are made at the fill run's shared level (at
        // most 300, `0x47D34B`), before per-creature dungeon/sector/rank levelling.
        let items_grade = placement
            .fill_items_level
            .map_or(grade, |level| level.min(300));
        let held_grade = if placement.bronze_arms || placement.rides {
            rules.on_bronze(grade)
        } else {
            items_grade
        };
        // Hostile `CreateNPC` bosses/champions levelled at spawn (`!placement.unfought()`) skip
        // `first_fight` (`0x550E50`, docs/decisions/fight.md, "Bosses and champions levelled when
        // made"), so their held and worn items are remade directly at `grade` with quality key 0.
        let levelled_boss = placement.rank != fight::Rank::Common && !placement.unfought();
        let arms = Arms {
            base,
            plain: placement.plain,
            model: placement.model.clone(),
            holding: placement
                .holding
                .iter()
                .enumerate()
                .map(|(index, &held)| {
                    // `CreateNPC` (`0x484DEE`, docs/re/items.md, "A creature's items") remakes
                    // only category-5 weapons with a random quality key 0–3 via `quality::pass`,
                    // and `BY_RULES` (`0x484908`–`0x484C15`, docs/re/spawning.md) remakes its
                    // first item at `on_bronze(grade)` with key 0–3, both skipped when tag `0x7B`
                    // (`keep_items`, `0x482A8C`, `0x484D1F`) is set.
                    let values = if placement.made.1 && levelled_boss {
                        templates.make_or_kept(held.item, grade, (rules.difficulty(), 0), &mut dice)
                    } else if placement.made.1 {
                        if placement.ruled.held {
                            if index == 0 && !placement.keep_items {
                                let key = dice.below(4);
                                opensacred_rules::drops::make_with_quality(
                                    (templates, sockets),
                                    (held.item, held.category, held.kind),
                                    (rules.on_bronze(grade), rules.difficulty(), key),
                                    &mut dice,
                                )
                            } else {
                                templates.make_or_kept(
                                    held.item,
                                    spawning::CREATE_NPC_ITEMS_LEVEL,
                                    (rules.difficulty(), 0),
                                    &mut dice,
                                )
                            }
                        } else if held.category == WEAPON && !placement.keep_items {
                            let key = dice.below(4);
                            opensacred_rules::drops::make_with_quality(
                                (templates, sockets),
                                (held.item, held.category, held.kind),
                                (held_grade, rules.difficulty(), key),
                                &mut dice,
                            )
                        } else {
                            templates.record(held.item)
                        }
                    } else {
                        templates.make_or_kept(
                            held.item,
                            held_grade,
                            (rules.difficulty(), 0),
                            &mut dice,
                        )
                    };
                    (held, values)
                })
                .collect(),
            worn: placement
                .worn
                .iter()
                .map(|&(item, category)| {
                    let values = if placement.made.1 && levelled_boss {
                        templates.make_or_kept(item, grade, (rules.difficulty(), 0), &mut dice)
                    } else if placement.made.1 {
                        if placement.ruled.worn {
                            templates.make_or_kept(
                                item,
                                spawning::CREATE_NPC_ITEMS_LEVEL,
                                (rules.difficulty(), 0),
                                &mut dice,
                            )
                        } else if category == WEAPON && !placement.keep_items {
                            let key = dice.below(4);
                            opensacred_rules::drops::make_with_quality(
                                (templates, sockets),
                                (item, category, None),
                                (items_grade, rules.difficulty(), key),
                                &mut dice,
                            )
                        } else {
                            templates.record(item)
                        }
                    } else {
                        templates.make_or_kept(
                            item,
                            items_grade,
                            (rules.difficulty(), 0),
                            &mut dice,
                        )
                    };
                    (item, category, values)
                })
                .collect(),
            mounted: placement.rides,
        };
        for (held, values) in &arms.holding {
            if let Some(values) = values {
                bevy::log::debug!("npcs: {creature} holds {}: {values:?}", held.item);
            }
        }
        // Its health, full, with its items' bonuses to its attributes (`Arms::most_health`,
        // #1365).
        let rank = placement
            .rank
            .health(placement.creature.0, placement.class, rules);
        let most = arms.most_health((grade, placement.class), rank, rules);
        // A `SetHP`'s share of it (`0x48E280`, #1001), truncated.
        let current = placement
            .health_share
            .map_or(most, |share| most * share / 100);
        entity.insert(fight::Health {
            current,
            most,
            level: grade,
        });
        // One that a `SetHP` took to 0 before it was made dies as it comes, as one in the world
        // does ([`script_healths`]): quest 51's dying soldier, whose dialogue holds his body to be
        // spoken to (#2446, #2444).
        if current == 0 {
            entity.insert(Dies::unkilled());
        }
        let (values, hits) = arms.fight(grade, rules);
        let names = placement.clips.clone().of_creature(creature);
        let [walk_speed, run_speed] = names.speeds(placement.speed);
        // Its walk and run by its computed pace and `0x5467A0`'s gait fallback (`0x4F75F0`,
        // `0x585070`, #599).
        let pace = values.0.pace_factor();
        mind.speed = walk_speed * pace;
        mind.run = run_speed * pace;
        mind.fly = minds::FLIES_AT * pace;
        if placement.rank != fight::Rank::Common {
            bevy::log::debug!(
                "npcs: {creature} is a {:?} of level {grade}",
                placement.rank
            );
        }
        entity.insert((
            values,
            arms,
            fight::Ranked(placement.rank),
            fight::Worth(placement.base.experience),
            fight::Regenerates::new(fight::regeneration(&base, grade, &skills, rules)),
        ));
        // A boss or a champion not hostile to the hero takes its level at its first fight; one
        // hostile to it, levelled as it is made where the original's look levels it, takes the
        // levelling's mark (`0x550E50`; docs/decisions/fight.md, "Bosses and champions levelled
        // when made"), except a fill's black rider (`bronze_arms`), which `0x564D60(L, 1, 0)`
        // makes without `0x550E50` (docs/re/horses.md, "The pair's making").
        if placement.unfought() {
            entity.insert(fight::Unfought {
                big: record_flags & crowd::BIG != 0,
            });
        } else if placement.rank != fight::Rank::Common && !placement.bronze_arms {
            mind.levelled();
        }
        entity.insert((
            Npc {
                gltf: assets.load_tracked(placement.model.clone()),
                model: placement.model.clone(),
                names,
                graph: None,
                player: None,
                hands_empty: placement.equipment.is_empty(),
                instrument: None,
                hits,
                pace,
                time: 1.0,
                stilled: None,
            },
            crowd::InTheWay::of(record_flags, word, level),
            mind,
            arrows::Size(placement.size),
            models::Unposed,
        ));
        // A horse, of its class (`+0x400`, 1 where none, #2299), or boat 1879 (`horses::BOAT`;
        // docs/re/horses.md, "The types and the links", `0x4EBCA0`, `0x54FC20`).
        if placement.class == HORSES_CLASS || creature == opensacred_rules::horses::BOAT {
            entity.insert(crate::riding::Horse {
                class: opensacred_rules::horses::class(placement.horse_class),
            });
            if creature == opensacred_rules::horses::BOAT {
                entity.insert(crate::riding::Boat);
            }
            // A stable's, of its trader (#2300).
            if placement.class == HORSES_CLASS
                && let Some(trader) = &placement.stock
            {
                entity.insert(crate::stables::Stabled {
                    trader: trader.clone(),
                });
            }
        }
        // Its walk onto the floor its `NPC_Goto` names, of the building there, and for the
        // floor 0 onto its own level as the record runs, as it is made (`0x49E210`): the start's
        // novice, made outside the chapel, so stops inside its door, on the chapel's floor
        // where no way leads to her target on the ground (#2481).
        if let Some(((tx, ty), speed)) = placement.walk {
            let floor = placement.walk_floor;
            let onto = if floor > 0 {
                i32::try_from(tx)
                    .ok()
                    .zip(i32::try_from(ty).ok())
                    .and_then(|cell| heights.on_floor(cell, floor))
            } else {
                level
            };
            let to = iso::ground(tx as f32 + 0.5, ty as f32 + 0.5);
            let walk = if placement.walk_strolls {
                Walk::to(to, level, speed * pace)
            } else {
                Walk::run(to, level, speed * pace)
            };
            entity.insert(walk.onto(onto).idle());
        }
    }
    let id = entity.id();
    if !placement.object
        && let Some(seconds) = placement.butterflies
    {
        crate::knockouts::white(commands, id, seconds);
    }
    id
}

/// The most health of a creature of `placement` at the level `grade`, by its base, hardened where
/// it is hostile to the hero, its level, its class, its skill 10 and its rank (`0x5658F0`); a
/// crab's or a fish's the stats' own.
pub(super) fn most_health(placement: &Placement, grade: u32, rules: &fight::Rules) -> u32 {
    if placement.plain {
        return PLAIN_HEALTH;
    }
    let skills = fight::skills(&placement.base, grade, placement.plain);
    let rank = placement
        .rank
        .health(placement.creature.0, placement.class, rules);
    let hostile = minds::hostile_to_heroes(placement.side, placement.creature.0);
    let base = opensacred_rules::fight::Base {
        hardened: rules.hardened(hostile),
        ..placement.base.0
    };
    fight::most_health(&base, (grade, placement.class), &skills, rank, rules)
}

/// The health `health` as the share of it that a creature of `placement` keeps, its most made
/// anew of its level ([`most_health`]): a changed creature's (#1064).
pub(super) fn health_kept(
    health: fight::Health,
    placement: &Placement,
    rules: &fight::Rules,
) -> fight::Health {
    let most = most_health(placement, health.level, rules);
    let current = u64::from(most) * u64::from(health.current.min(health.most))
        / u64::from(health.most.max(1));
    fight::Health {
        current: u32::try_from(current).unwrap_or(most),
        most,
        level: health.level,
    }
}

/// An item's texture, repeated, as a glTF texture without a sampler is: the models' texture
/// coordinates run past the image (the lid of `chest.grn` from -0.99 to -0.36).
pub(crate) fn load_texture(assets: &AssetServer, texture: &str) -> Handle<Image> {
    assets
        .load_tracked_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler.set_address_mode(ImageAddressMode::Repeat);
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load(texture.to_owned())
}

/// The type's flag that puts an FX object in the draw list 4 (`0x4280F0`, docs/re/drawing.md,
/// "The models"; #2941).
pub(super) const LIST_4: u32 = 0x80_0000;

/// An item's category (`items.pak +0x2E`, the third byte of the word at `+0x2C`).
pub(crate) fn category(item: &Item) -> u8 {
    item.words_14[6].to_le_bytes()[2]
}

/// Spawns a bare creature of type `creature` and `Creature.pak` `class` at `(0, 0)` for tests in
/// other modules.
#[cfg(test)]
pub(crate) fn spawn_creature_for_test(
    world: &mut bevy::prelude::World,
    creature: u32,
    class: u8,
) -> Entity {
    let placement = Placement {
        creature: (creature, 0, 0),
        class,
        cell: (0, 0),
        speed: [100.0, 200.0],
        ..Placement::default()
    };
    let mut state = bevy::ecs::system::SystemState::<(
        Commands,
        Res<Npcs>,
        Res<Heights>,
        Res<buildings::Buildings>,
        Res<AssetServer>,
    )>::new(world);
    let (mut commands, npcs, heights, states, assets) =
        state.get_mut(world).expect("spawn_creature_for_test state");
    let entity = spawn(
        &mut commands,
        &placement,
        &heights,
        &states,
        &assets,
        (1, &npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
    );
    state.apply(world);
    entity
}
