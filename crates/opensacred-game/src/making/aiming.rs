//! The right button's order of the selected art on a hostile creature or a point ([`aim`]), and
//! whether an art reaches its enemy or its point from where the hero stands ([`enemy_reached`],
//! [`point_reached`], [`mortar_reaches`]).

use super::*;

/// Whether the mortar 1086 may be made at `point` on the level `on`, made from `here` on the level
/// `level` (`0x51D840`, its case of 1086): the point on the maker's floor (`0x6354D0` against
/// the maker's `+0x2C`, `0x449930`), and where the maker stands in a dungeon's sector (`dungeon`;
/// `0x63D260`, `0x622E20`) a straight way of cells that `walkable` takes to it (`0x4FCC80`);
/// outside one the shell flies over whatever lies between.
pub(crate) fn mortar_reaches(
    (here, level): (Vec3, crate::terrain::Level),
    (point, on): (Vec3, crate::terrain::Level),
    dungeon: bool,
    walkable: impl Fn(crate::paths::Cell) -> bool,
) -> bool {
    level == on && (!dungeon || crate::paths::straight(here.xz(), point.xz(), walkable))
}

/// Whether an art of the launch type 1 may be made at the enemy standing at `target`, made from
/// `here` on the level `level` (`0x51D840`, its case 1): a line of sight to it, the straight way's
/// test with the flyer's flag (`0x51DD7B`), else a way to its place (`0x4F7710` at `0x51DDC5`;
/// docs/re/arts.md, "The special weapon arts", #3361), whose search leaves the hero's clip's
/// rate alone (docs/decisions/arts.md, "Cursor's art test leaves the hero's stance's rate"); the
/// line from a dungeon's sector or not (`dungeon`).
pub(crate) fn enemy_reached(
    (here, level): (Vec3, crate::terrain::Level),
    target: Vec3,
    heights: &crate::terrain::Heights,
    dungeon: bool,
) -> bool {
    crate::paths::straight(here.xz(), target.xz(), |cell| {
        heights.flown_onto(cell, level, dungeon)
    }) || crate::ai::way_to(
        here,
        level,
        opensacred_rules::minds::Spot::new(target.x, target.z),
        heights,
    )
}

/// Whether an art of the launch type 3 may be made at `point` on the level `on`, made from `here`
/// on the level `level` (`0x51D840`, its case 3): the point on the maker's floor (`0x6354D0`
/// against `0x449930`, asked where either stands above the ground), a straight line of cells that
/// `flown` takes to it, the test with the flyer's flag, over the water and the fences
/// (`0x4FCC80`, #3358), and a cell there that `stands` takes (`0x636890`); a jump's and the
/// Daemon's charge's start too, on the maker's own floor (`0x505B6E`, `0x51B65D`).
pub(crate) fn point_reached(
    (here, level): (Vec3, crate::terrain::Level),
    (point, on): (Vec3, crate::terrain::Level),
    (flown, stands): (
        impl Fn(crate::paths::Cell) -> bool,
        impl Fn(crate::paths::Cell) -> bool,
    ),
) -> bool {
    level == on
        && crate::paths::straight(here.xz(), point.xz(), &flown)
        && stands(crate::paths::cell_of(point.x, point.z))
}

/// On a press of the right button on a hostile creature alive that the cursor picks
/// (`under_cursor`), the hero makes the selected art on it (a launch on an enemy, the type 1), its
/// attack ending; with the art not ready it walks to the creature's place instead, as the
/// original's handler of the order takes it (about `0x52FE40`, docs/re/arts.md, "The right
/// button", #654), and with Ctrl held does nothing, the walk to himself that the original's then
/// posts doing nothing (`0x52FE9D`, seen, #3434); a ready art that the launch test refuses stops
/// him ([`stand_refused`]). With Ctrl held a leap, a special arrow or a class's bow art with a
/// bow in hand is made on bare ground too, at its point, its launch test skipped
/// ([`opensacred_rules::arts::launch_skipped`]). A press of the left button ends an order not yet
/// under way. A held hero takes no press (`hero_held`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub(crate) fn aim(
    mut commands: Commands,
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, under, heights, buildings, dungeons): (
        Res<crate::hud::Pointer>,
        Res<crate::under_cursor::UnderCursor>,
        Option<Res<crate::terrain::Heights>>,
        Option<Res<crate::buildings::Buildings>>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
    camera: Single<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
    (selected, arts, pack, mut tramples): (
        Res<Selected>,
        Option<Res<HeroArts>>,
        Option<Res<crate::pickup::Pack>>,
        MessageWriter<crate::trample::Start>,
    ),
    (creatures, corpses, ranks, experience, followers, ways, bearers): (
        Query<(Entity, &GlobalTransform, &Mind, &Health), Without<Dies>>,
        Query<(Entity, &GlobalTransform, &crate::npcs::Corpse)>,
        Query<&fight::Ranked>,
        Option<Res<fight::Experience>>,
        Query<(&crate::followers::Follower, Option<&crate::crowd::InTheWay>)>,
        Query<&crate::crowd::InTheWay>,
        Query<&crate::effects::Effects>,
    ),
    mut heroes: Query<
        (
            Entity,
            &GlobalTransform,
            &mut Body,
            Has<Playing>,
            Option<&crate::effects::Effects>,
            Option<&crate::riding::Seat>,
            Option<&fight::Holding>,
            Has<Making>,
        ),
        (
            Without<Dies>,
            Without<fight::Downed>,
            Without<fight::Pushed>,
            Without<crate::hero_held::HeroHeld>,
        ),
    >,
) {
    if buttons.just_pressed(MouseButton::Left) {
        // A walk or an attack takes the order on its way, which ends a running combo ([`Cut`]).
        for (hero, _, _, playing, .., making) in &heroes {
            if !playing && making {
                commands.entity(hero).remove::<Making>().insert(Cut);
            }
        }
    }
    if !buttons.just_pressed(MouseButton::Right) {
        return;
    }
    let (Some(cursor), Some(art), Some(arts)) = (pointer.0, selected.0, arts) else {
        return;
    };
    // A combo on the right button is the combos' to run (`combos`, #1531).
    if crate::combos::is_combo(art) {
        return;
    }
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    let under = under.0;
    let picked = under.and_then(|entity| {
        let (_, at, mind, health) = creatures.get(entity).ok()?;
        (mind.hostile() && health.current > 0).then(|| (entity, at.translation()))
    });
    // The dead creature under the cursor, an art of the launch type 4's (`0x51D840`, case 4).
    let dead = under
        .and_then(|entity| corpses.get(entity).ok())
        .map(|(entity, at, _)| (entity, at.translation()));
    let selected = art;
    for (hero, at, mut body, playing, effects, seat, holding, _) in &mut heroes {
        if playing {
            continue;
        }
        // The art of the hero's form for the selected one (`0x552370`).
        let art = arts::right_button(selected, arts.kind, |key| {
            effects.is_some_and(|effects| effects.holds_any(&[key]))
        });
        let launch = launch(&arts, art);
        let spell = art < 1000;
        let ctrl = keys.pressed(crate::controls::Action::StrikeAtOnce);
        // Ctrl held skips the launch test of a leap, a special arrow or a class's bow art with a
        // bow in hand (`0x4FD462`).
        let skips = ctrl
            && opensacred_rules::arts::launch_skipped(
                art,
                arts.kind,
                holding.map_or(0, |holding| holding.class),
            );
        // The right button on the hero himself, picked, makes him the target (seen: the
        // Gladiator's 1015, of the launch type 2, made on himself so, and on himself by a click
        // on the ground too; refused on a hostile creature).
        let on_hero = under == Some(hero);
        // The order's point, the walkable cell under the cursor whatever it picks, as the hero's
        // walk takes it (`0x617BF6` to `0x617C1D`; `pick`), else where the cursor's line meets
        // the hero's height (docs/re/arts.md, "The right button").
        let along = (at.translation().y - ray.origin.y) / ray.direction.y;
        let landing = heights
            .as_deref()
            .zip(buildings.as_deref())
            .and_then(|(heights, buildings)| {
                crate::pick::pick(ray, heights, buildings, (at.translation().y, body.level()))
            })
            ;
        let ground = landing.as_ref().map_or(ray.origin + ray.direction.as_vec3() * along, |picked| picked.point);
        let ground_jump = ctrl && arts::style(art) == Some(Style::Jump) && picked.is_none();
        if ground_jump && landing.is_none() {
            continue;
        }
        // Whether a creature alive is under the cursor, which an art of the launch type 2 that
        // is no friend's refuses.
        let over_creature =
            under.is_some_and(|entity| entity != hero && creatures.contains(entity));
        // The order's target, the place the hero walks to where the art is not ready, and its
        // point; none where the launch test makes him his own target, so that he keeps his
        // facing (`0x51D840`; docs/decisions/arts.md, "Self-made arts keep the maker's facing").
        let (target, place, point) = match (launch, on_hero, picked) {
            _ if ground_jump => (hero, ground, Some(ground)),
            (Some(3), ..) => (hero, ground, Some(ground)),
            (Some(4), ..) => match dead {
                Some((corpse, place)) => (corpse, place, Some(ground)),
                None => {
                    info!("making: {art} wants a dead creature under the cursor");
                    continue;
                }
            },
            // A spell of the launch type 5 takes its caster for its target, whatever the cursor
            // is on (`0x51D840`).
            (Some(5), ..) if spell => (hero, at.translation(), Some(ground)),
            (Some(2), true, _) => (hero, at.translation(), None),
            // The Daemon's forms pass over any creature alive, made on her with it for the
            // order's target, which she and her mount turn to (`0x51D840`, its type 2 case;
            // `arts::mount_turn`, `boons`).
            (Some(2), false, _)
                if arts::forms(art)
                    && let Some(creature) =
                        under.filter(|&entity| entity != hero).and_then(|entity| {
                            let (_, place, _, health) = creatures.get(entity).ok()?;
                            (health.current > 0).then(|| (entity, place.translation()))
                        }) =>
            {
                (creature.0, creature.1, Some(ground))
            }
            // A follower of his alive on his floor, his friend (`0x5490B0`, #3124).
            (Some(2), false, _)
                if let Some(friend) = under.and_then(|entity| {
                    let (_, place, _, health) = creatures.get(entity).ok()?;
                    let (follower, way) = followers.get(entity).ok()?;
                    let on_floor = way.is_none_or(|way| way.level == body.level());
                    (follower.master == hero && health.current > 0 && on_floor)
                        .then(|| (entity, place.translation()))
                }) =>
            {
                (friend.0, friend.1, Some(ground))
            }
            (Some(2), false, _) if over_creature => {
                info!("making: {art} wants a friend, or the hero himself, under the cursor");
                continue;
            }
            // On the ground the launch test makes him its target (`0x51D840`; seen, #4046).
            (Some(2), false, _) => (hero, at.translation(), None),
            (_, true, _)
                if matches!(
                    arts::style(art),
                    Some(Style::Boon | Style::Frenzy | Style::Bolts | Style::Glance)
                ) =>
            {
                (hero, at.translation(), None)
            }
            // The dash is made at the ground under the cursor; the changeling, of the launch
            // type 0, keeps a creature under it for its target and is made where the hero
            // stands (`0x51D840`; seen, #4124).
            _ if arts::style(art) == Some(Style::Dash) => (hero, ground, Some(ground)),
            // An art of the launch type 5 over a creature is made on himself (`0x51D840`; seen,
            // #4046), and on the ground on himself toward its point.
            (Some(5), _, Some(_)) => (hero, at.translation(), None),
            (Some(5), _, None) => (hero, at.translation(), Some(ground)),
            (_, _, Some((entity, place))) => (entity, place, Some(ground)),
            // An art of the launch type 0 admits the ground under the cursor, of no target, the
            // pick of himself dropped (`0x51D840`, `0x61762A`; seen for the traps, the guns and
            // the spells, #4046).
            (Some(0), _, None) => (hero, ground, Some(ground)),
            _ if skips => (hero, ground, Some(ground)),
            _ => continue,
        };
        let riding = crate::riding::riding_with(seat, holding);
        // The class of what the hero holds, which the launch test asks (`0x546F80(0)`).
        let class = holding.map_or(0, |holding| holding.class);
        // From the saddle an art that may not be made on horseback reaches the horse, whose
        // trample it starts where it may (`0x52FEEB`, `trample`).
        if let Some(bow) = riding
            && arts.arts.get(art).is_some()
            && !arts.on_horseback(art, bow)
        {
            tramples.write(crate::trample::Start);
            continue;
        }
        // An art not ready asks no launch test: it walks him to its target's place, or under
        // Ctrl does nothing; a ready one the launch test refuses stops him where he stands,
        // nothing played, nothing told (`arts::click`).
        let ready = arts.arts.get(art).is_none() || arts.arts.ready(art);
        let refusal = 'refusal: {
            if !ready || skips || ground_jump {
                break 'refusal None;
            }
            // The launch test's levels (`opensacred_rules::arts::launch_refused`, #3857): the
            // target's level, a corpse's where it lies, or the floor under the cursor of a point.
            let point_level = || {
                let (Some(heights), Some(buildings)) = (heights.as_deref(), buildings.as_deref())
                else {
                    return body.level();
                };
                crate::pick::pick(ray, heights, buildings, (at.translation().y, body.level()))
                    .and_then(|picked| picked.level)
            };
            let target_level = match launch {
                Some(3) => Some(point_level()),
                _ if target == hero => None,
                _ => crate::npcs::level_of(
                    ways.get(target).ok(),
                    None,
                    corpses.get(target).ok().map(|(.., corpse)| corpse),
                ),
            };
            if launch.is_some_and(|launch| {
                opensacred_rules::arts::launch_refused(launch, body.level(), target_level)
            }) {
                break 'refusal Some("on another level");
            }
            // An art on an enemy wants a line of sight or a way to it (`0x51DD7B`, `0x51DDC5`,
            // #3361); refused, the hero's own play blends his stance in (`hero::run`;
            // docs/decisions/arts.md, "Refused art's stance at the hero's blend").
            if launch == Some(1)
                && target != hero
                && heights.as_deref().is_some_and(|heights| {
                    let here = at.translation();
                    let dungeon = dungeons
                        .as_deref()
                        .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
                    !enemy_reached((here, body.level()), place, heights, dungeon)
                })
            {
                break 'refusal Some("no line nor way to it");
            }
            // The stone, the cage, 19, 36 and the master's bite 1031 are refused at a creature
            // above their bound of levels (`0x51D840` at `0x51D90D`, #3239).
            let hero_level = experience
                .as_deref()
                .map_or(1, |experience| experience.level);
            if launch == Some(1)
                && target != hero
                && let Ok((_, _, mind, _)) = creatures.get(target)
                && let Some(level) = arts.arts.level_in_play(
                    art,
                    Creature {
                        kind: arts.kind,
                        level: hero_level,
                        player: true,
                    },
                )
            {
                let boss = ranks
                    .get(target)
                    .is_ok_and(|rank| rank.0 == fight::Rank::Boss);
                let admits = opensacred_rules::spells::level_admits(
                    art,
                    (mind.level, boss),
                    (hero_level, level),
                );
                if !admits {
                    break 'refusal Some("of a level too high");
                }
            }
            None
        };
        match arts::click(ready, ctrl, || refusal.is_none()) {
            arts::Click::Nothing => {
                info!("making: {art} is not ready: under Ctrl the hero does nothing");
            }
            arts::Click::Walks => {
                info!("making: {art} is not ready: the hero walks to {target}");
                commands
                    .entity(hero)
                    .remove::<(crate::attack::Attack, crate::attack::Striking, Making)>();
                body.send(place);
            }
            arts::Click::Stops => {
                let why = refusal.unwrap_or_default();
                info!("making: {art} refused at {target}, {why}: the hero stops");
                stand_refused(&mut commands, hero, &mut body, spell);
            }
            arts::Click::Makes => {
                let standing = heights
                    .as_deref()
                    .map(|heights| standing(heights, at.translation(), body.level()));
                // A spell's lock on its target's effects (`0x51DA76`).
                let locks = lock_holder(
                    (art, launch),
                    effects,
                    (target != hero).then(|| bearers.get(target).ok()),
                );
                match may_make(
                    &arts,
                    art,
                    (effects, locks, (pack.as_deref(), class), riding),
                    standing,
                ) {
                    Ok(()) => {
                        // A boon's target is its maker (the launch type 5, `0x51D840`).
                        let target = if matches!(
                            arts::style(art),
                            Some(
                                Style::Boon
                                    | Style::Frenzy
                                    | Style::Bolts
                                    | Style::Glance
                                    | Style::Dash
                            )
                        ) {
                            hero
                        } else {
                            target
                        };
                        info!("making: the hero makes {art} on {target}");
                        commands
                            .entity(hero)
                            .remove::<(crate::attack::Attack, crate::attack::Striking)>()
                            .insert(Making {
                                art,
                                target,
                                point,
                                level: None,
                            });
                    }
                    Err(why) => info!("making: {why}"),
                }
            }
        }
    }
}

/// Stops the hero where he stands whose art the launch test refuses, his walk and his attack
/// ended: a weapon art's state stops its maker (`0x4FE81A`, `0x54E6D0(1, 0)`), and a spell's
/// cast, which the walk gave way to, ends at its start (`0x51E1B7`; docs/re/arts.md, "The right
/// button").
fn stand_refused(commands: &mut Commands, hero: Entity, body: &mut Body, spell: bool) {
    commands
        .entity(hero)
        .remove::<(crate::attack::Attack, crate::attack::Striking)>();
    if spell {
        body.stop();
    } else {
        body.halt();
    }
}
