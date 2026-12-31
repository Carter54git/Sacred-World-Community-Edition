//! The spells' effects that wait for their clocks and the shields that a creature casts on its
//! friends: [`Shielding`], its clock run by [`shield`], [`give`] and [`skin()`] (docs/re/arts.md,
//! "The Mage's other spells"; docs/re/effects.md, "The holy shield, the shield wall, the mana's
//! spring and the regeneration").

use super::*;

/// A spell's effects waiting for its object's clock, the stone skin's, the quickening's, the
/// shield wall's or the crusader's strength's: what is left of it in the world's seconds, and
/// the skin its action 6 asks with them, if any, for its seconds (`skins`;
/// docs/decisions/spawning.md, "Following effects go with their bearers").
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Shielding {
    pub(super) left: f32,
    pub(super) effects: Vec<(Effect, f32)>,
    #[serde(with = "crate::skins::kept")]
    pub(super) skin: Option<(crate::skins::Overlay, f32)>,
}

impl bevy::ecs::entity::MapEntities for Shielding {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A spell's effects waiting for its object's clock, which a save keeps with the skin they ask
/// (#3767).
impl crate::doings::Saves for Shielding {
    type Saved = Shielding;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(self.clone())
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A creature's shield on its friend `bearer` (#1854), at the spell's level `level`: the stone
/// skin's effects once its shield's time runs at the caster's cast rate `rate`, or the fire skin
/// about the friend for the record's value 0 in seconds, striking what is hostile to the caster
/// (the hero), with the record's effects and its turning aside at once.
pub(crate) fn skin(
    commands: &mut Commands,
    (record, level): (&opensacred_data::tables::Spell, u32),
    (caster, bearer, on): (Entity, Entity, Level),
    rate: f32,
    damages: [f32; 4],
) {
    if record.id == STONE_SKIN {
        commands.entity(bearer).insert(Shielding {
            left: SHIELD_TIME / rate.max(f32::EPSILON),
            effects: spells::effects(record, level),
            skin: Some((
                crate::skins::Overlay::Glow,
                fight_seconds(spells::value(record, 0, level)),
            )),
        });
        crate::light_strikes::strike(commands, StrikeKind::StoneSkin, (bearer, bearer), rate);
        return;
    }
    let Some(area) = spells::area(FIRE_SKIN) else {
        return;
    };
    let mut made = commands.spawn((
        Aura {
            caster,
            follows: Some(bearer),
            reach: area.reach,
            classes: area.classes,
            damages: Some(damages),
            gives: Vec::new(),
            key: FIRE_SKIN,
            level: on,
            left: fight_seconds(spells::value(record, 0, level)),
            cooldown: 0.0,
            strikes: Strikes::About,
        },
        Transform::default(),
        Visibility::Inherited,
        DespawnOnExit(AppState::InGame),
    ));
    // A creature's fire skin looks as its system's, in blue (`fire_skins`), its bearer in a skin
    // of lava for its seconds (`skins`).
    made.insert(crate::fire_skins::Look::Skin {
        hero: false,
        bearer: Some(bearer),
    });
    commands.entity(bearer).insert(crate::skins::Asked(
        crate::skins::Overlay::Lava,
        fight_seconds(spells::value(record, 0, level)),
    ));
    let mut given = spells::turning(record, level);
    given.extend(spells::effects(record, level));
    give(commands, bearer, given);
}

/// Gives `bearer` the effects `given`, each for its seconds.
pub(crate) fn give(commands: &mut Commands, bearer: Entity, given: Vec<(Effect, f32)>) {
    if given.is_empty() {
        return;
    }
    debug!("spells: {bearer} takes {given:?}");
    commands
        .entity(bearer)
        .entry::<Effects>()
        .or_default()
        .and_modify(move |mut effects| {
            for (effect, seconds) in given {
                effects.add(effect, seconds);
            }
        });
}

/// Runs each waiting spell's clock ([`Shielding`]) and gives its effects as it passes (its
/// system's update and the action 6; docs/decisions/spawning.md, "Following effects go with their
/// bearers").
pub(super) fn shield(
    time: Res<Time>,
    mut commands: Commands,
    mut shields: Query<(Entity, &mut Shielding)>,
) {
    for (bearer, mut shielding) in &mut shields {
        shielding.left -= time.delta_secs();
        if shielding.left > 0.0 {
            continue;
        }
        let given = std::mem::take(&mut shielding.effects);
        commands.entity(bearer).remove::<Shielding>();
        give(&mut commands, bearer, given);
        // Its overlay with its effects (the event `0x109`).
        if let Some((overlay, seconds)) = shielding.skin {
            commands
                .entity(bearer)
                .insert(crate::skins::Asked(overlay, seconds));
        }
    }
}
