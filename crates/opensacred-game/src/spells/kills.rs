//! The Daemon's kills: a kill under her tentacles' or her call's effect ([`killed`]) raises a
//! tentacle ([`Tentacle`], [`TentacleAura`]) or the call's value, which falls with the time
//! ([`doom`]) (docs/re/effects.md, "The tentacles", "The call of death's sign").

use super::*;

/// Each creature that the hero kills (its fall not a creature's) while the hero holds the
/// tentacles' effect bursts, whatever its class, and raises a tentacle at its place, which strikes
/// about itself once a second for the record's value 1, 10 s, and its sink (`0x533818`,
/// `0x53382F`, #2104; docs/re/fight.md, "The kill under the tentacles"): an undead whose rise was
/// rolled dies its last death there, its rewards given, a skeleton warrior whole
/// (`undead::Fate::last_under_tentacles`; docs/decisions/fight.md, "The undead's death under
/// the tentacles is its last"). While the hero holds the call of death's, it raises its value
/// and the object 1010 sounds and shows its sign at the corpse (`0x5339F3`, `doom_signs`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy observer takes its queries as arguments"
)]
pub(super) fn killed(
    died: On<Insert<Dies>>,
    mut commands: Commands,
    arts: Option<Res<crate::arts::HeroArts>>,
    dead: Query<
        (
            (&Dies, Option<&crate::undead::Rises>),
            &GlobalTransform,
            Option<&InTheWay>,
            Option<&crate::arrows::Size>,
            (Has<crate::npcs::Talk>, Option<&crate::npcs::OnDeath>),
        ),
        Without<Body>,
    >,
    mut heroes: Query<(Entity, &mut Effects, Option<&Combat>), With<Body>>,
    mut points: MessageWriter<crate::sfx::PlayAt>,
) {
    let Ok(((dies, rises), at, way, size, (talks, on_death))) = dead.get(died.entity) else {
        return;
    };
    // A sudden death is no strike's kill (`0x52F3C3`, #4044); a changed skeleton warrior's new
    // body is the kill's own, already counted.
    if dies.by_creature || dies.sudden || rises.is_some_and(|rises| rises.changes_into().is_some())
    {
        return;
    }
    let Some((hero, mut effects, combat)) = heroes.iter_mut().next() else {
        return;
    };
    if effects.change(spells::DOOMED, |doom| {
        doom.value = spells::doom_kills(doom.value, doom.level);
    }) {
        points.write(crate::sfx::PlayAt {
            sound: crate::sfx::Of::Id(DOOM_KILL_SOUND),
            point: at.translation(),
            rate: (0.5, crate::sfx::Roll::None),
            factor: 1.0,
        });
        // Its sign at the corpse, of the dead type's size (`doom_signs`).
        let size = size.map_or(opensacred_rules::arrows::SIZE, |size| size.0);
        crate::doom_signs::show(&mut commands, at.translation(), size);
    }
    let tentacles = effects
        .timed()
        .iter()
        .find(|timed| timed.effect.id == spells::TENTACLED)
        .map(|timed| u32::try_from(timed.effect.whole).unwrap_or(1));
    let (Some(level), Some(arts)) = (tentacles, arts) else {
        return;
    };
    let Some(record) = arts
        .tables
        .spells
        .iter()
        .find(|s| s.id == spells::TENTACLES)
    else {
        return;
    };
    let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
    let damages = bolt_damages(record, i32::try_from(level).unwrap_or(1), multipliers);
    commands.spawn((
        Aura {
            caster: hero,
            follows: None,
            reach: spells::TENTACLE_REACH,
            classes: &[],
            damages: Some(damages),
            gives: Vec::new(),
            key: spells::TENTACLES,
            level: way.and_then(|way| way.level),
            left: spells::tentacle_seconds(record, level),
            cooldown: 0.0,
            strikes: Strikes::About,
        },
        Tentacle {
            stands: fight_seconds(spells::value(record, 1, level)),
        },
        Transform::from_translation(at.translation()),
        Visibility::Inherited,
        crate::hums::Hum(TENTACLES_LOOP),
        DespawnOnExit(AppState::InGame),
    ));
    // Not followed (#5607): a body that a dialogue or a script holds takes the burst's cloud and
    // sound, then dies and lies as any, an undead so held rising as rolled (`0x4E9869`).
    let held = talks || on_death.is_some_and(|on_death| on_death.0.holds());
    if !held {
        commands.entity(died.entity).insert(crate::undead::Bursts);
    }
    debug!(
        "spells: a tentacle rises at {} for {damages:?}",
        died.entity
    );
}

/// A tentacle at a corpse (1013 of the variant 1, `0x7B1990`): how long it stands before it
/// sinks; its tendrils and rings rise from it (`tentacles`).
#[derive(Component, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the particles' tentacle (`opensacred_rules::particles::Tentacle`), which the
// saves' layouts trace by name (#4097); RON writes no names.
#[serde(rename = "CorpseTentacle")]
pub(crate) struct Tentacle {
    pub(crate) stands: f32,
}

/// The tentacles' aura about the Daemon (1013 of the variant 0, `0x52829F`, `0x7B1990`): whom it
/// follows and for how long, her effect's seconds; its rings turn about her feet
/// (`tentacles`), which ends it.
#[derive(Component, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the particles' tentacle aura (`opensacred_rules::particles::TentacleAura`),
// which the saves' layouts trace by name (#4097); RON writes no names.
#[serde(rename = "SpellTentacleAura")]
pub(crate) struct TentacleAura {
    #[serde(with = "crate::names::required")]
    pub(crate) bearer: Entity,
    pub(crate) seconds: f32,
}

/// The call of death's value falls with the time to no less than 1 (`0x56373E`); the effects'
/// recomputation does not take it, so its change is not one of theirs.
pub(super) fn doom(time: Res<Time>, mut heroes: Query<&mut Effects, With<Body>>) {
    let dt = time.delta_secs();
    for mut effects in &mut heroes {
        effects
            .bypass_change_detection()
            .change(spells::DOOMED, |doom| {
                doom.value = spells::doom_fades(doom.value, doom.whole, dt);
            });
    }
}
