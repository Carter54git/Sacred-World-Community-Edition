//! The hero's order and its art's action by its style ([`make`]; docs/re/arts.md, "An art in a
//! strike", "The special weapon arts"): what they read and change ([`Around`], [`Parts`]), the art
//! in play brought to each frame ([`advance`], [`Act`]) and carried out by its style's function in
//! the module of its kind; with a bow's or a gun's shot of an art ([`bow_shot`]), the Dwarf's sight
//! and his `Rundum`'s gathering ([`in_sight`], [`gathers`]), the guns' sounds ([`gun_sound`])
//! and the whirling blow's spin ([`spin`]).
//!
//! The strikes are the rules' (`arts::attacke_target`, `fight::art_strike`), the first starting
//! the regeneration of every art of its kind. A spell acts once the share of its clip still to
//! play falls below its own (`opensacred_rules::spells`, #872), and `spells` carries out what it
//! does.

use bevy::animation::RepeatAnimation;
use bevy::ecs::system::SystemParam;

use super::*;

/// The rate the hero's art of `action` plays its clip at, before its motion's own factor: from the
/// saddle by its `saddle` rate, the attack's clip speed (`0x593320`'s rate; seen 1.54 at the speed
/// 154, #2908) or 1.0; on foot its `rate` times the casts' rate (the Dwarf's guns', `0x518CF6`,
/// #4374), itself where it is fixed, or times the attack's clip speed, by what `action` takes.
pub(super) fn art_rate(
    action: &hero::ArtNode,
    rate: f32,
    saddle: Option<SaddleRate>,
    (clip_speed, cast_rate): (f32, f32),
) -> f32 {
    match saddle {
        Some(SaddleRate::Attack) => clip_speed,
        Some(SaddleRate::One) => 1.0,
        None if action.cast => cast_rate * rate,
        None if action.fixed => rate,
        None => clip_speed * rate,
    }
}

/// A whole distance on the ground, as the original's integer square root gives it.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a distance on the ground, whole and positive, far below the integers' range"
)]
pub(crate) fn whole_distance(a: Vec3, b: Vec3) -> u32 {
    (a - b).xz().length().round() as u32
}

/// The art whose shot the art `art` makes with a weapon in hand, `ranged` a bow or a crossbow and
/// `gun` a gun: a class's own `Rundum`, `Hardhit` or `Attacke`, the Daemon's 1092 among them, with
/// a bow or a crossbow and not a gun (`0x4FD0F0`, `0x51B475`; #2238, #2275, #5042); none for any
/// other art or weapon.
pub(super) fn bow_shot(art: u16, ranged: bool, gun: bool) -> Option<u16> {
    [
        (arts::bow_rundum as fn(u16) -> bool, arts::BOW_RUNDUM),
        (arts::bow_hardhit, arts::BOW_HARDHIT),
        (arts::bow_attacke, arts::BOW_ATTACKE),
    ]
    .into_iter()
    .find(|(own, _)| own(art))
    .map(|(_, shot)| shot)
    .filter(|_| ranged && !gun)
}

/// The creatures alive: their places, minds and health ([`Around::creatures`]).
pub(super) type Living<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlobalTransform,
        &'static Mind,
        &'static Health,
    ),
    (Without<Dies>, Without<Body>),
>;

/// The creatures that die or lie dead: their places and minds, their own while they die, kept
/// once they lie ([`Around::dying`]).
pub(super) type Lying<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlobalTransform,
        Option<&'static Mind>,
        Option<&'static crate::npcs::Stashed>,
    ),
    With<Dies>,
>;

/// What the hero's order and its art read and change about the hero: [`make`]'s resources, queries
/// and messages, which the functions of the styles take.
#[derive(SystemParam)]
pub(super) struct Around<'w, 's> {
    /// The commands that change the world.
    pub(super) commands: Commands<'w, 's>,
    /// The world's tick of this frame, at which the order and the executors run.
    pub(super) tick: Res<'w, WorldTick>,
    /// The game's speed, which the clips' rates take.
    pub(super) speed: Res<'w, GameSpeed>,
    /// The mouse's buttons.
    pub(super) buttons: Res<'w, ButtonInput<MouseButton>>,
    /// The day's clock, whose phase tells the Vampiress's day from her night.
    pub(super) clock: Option<Res<'w, crate::daynight::Clock>>,
    /// The fight's rules.
    pub(super) rules: Res<'w, fight::Rules>,
    /// The hero's experience and level.
    pub(super) experience: Res<'w, Experience>,
    /// The dice of the hero's arts.
    pub(super) dice: ResMut<'w, Dice>,
    /// The clips, whose lengths the arts read.
    pub(super) animations: Res<'w, Assets<AnimationClip>>,
    /// Each clip's own factor of its rate.
    pub(super) factors: Res<'w, crate::motions::Factors>,
    /// The weapon sets, which the hero's hands hold.
    pub(super) sets: Option<Res<'w, crate::sets::WeaponSets>>,
    /// The items' tables.
    pub(super) tables: Option<Res<'w, crate::drops::Tables>>,
    /// The animation graphs.
    pub(super) graphs: Res<'w, Assets<AnimationGraph>>,
    /// The creatures alive: their places, minds and health.
    pub(super) creatures: Living<'w, 's>,
    /// The creatures that die or lie dead, whom a kick's sparks still reach and an order walks
    /// on to.
    pub(super) dying: Lying<'w, 's>,
    /// The models' children, through which their bones are found.
    pub(super) children: Query<'w, 's, &'static Children>,
    /// The bones by their names and places.
    pub(super) bones: Query<'w, 's, (&'static Name, &'static GlobalTransform)>,
    /// The strikes sent.
    pub(super) hits: MessageWriter<'w, fight::Hit>,
    /// The weapon swings heard at hits within reach (`0x4EA6FD` in `0x4EA3F0`).
    pub(super) blows: MessageWriter<'w, crate::sfx::Blow>,
    /// The hero's battle cries.
    pub(super) cries: MessageWriter<'w, crate::voices::BattleCry>,
    /// The arts made, as their clips begin, which the events' channel tells.
    pub(super) made: MessageWriter<'w, crate::events::Made>,
    /// The creatures' ranks, a boss's or a champion's.
    pub(super) ranks: Query<'w, 's, &'static fight::Ranked>,
    /// Who flies a jump's flight.
    pub(super) leaps: Query<'w, 's, (), With<Leap>>,
    /// The creatures' sizes.
    pub(super) sizes: Query<'w, 's, &'static crate::arrows::Size>,
    /// The bolts launched.
    pub(super) launches: MessageWriter<'w, crate::bolts::Launch>,
    /// The spells' acts, which `spells` carries out.
    pub(super) acts: MessageWriter<'w, crate::spells::Acts>,
    /// The dead creatures that may be raised.
    pub(super) corpses: Query<'w, 's, (&'static GlobalTransform, &'static crate::npcs::Corpse)>,
    /// The creatures' floors.
    pub(super) ways: Query<'w, 's, &'static crate::crowd::InTheWay>,
    /// The sounds played at a place.
    pub(super) points: MessageWriter<'w, crate::sfx::PlayAt>,
    /// The creatures nearest each cell.
    pub(super) nearest: Res<'w, crate::crowd::Nearest>,
    /// The creatures standing in each cell, which stop the hero's way.
    pub(super) crowd: Res<'w, crate::crowd::Crowd>,
    /// The ground's heights and cells, where one may stand and fly.
    pub(super) heights: Res<'w, crate::terrain::Heights>,
    /// The guns' shots heard.
    pub(super) fires: MessageWriter<'w, crate::sfx::Gunfire>,
    /// The hits' sparks.
    pub(super) sparks: MessageWriter<'w, Spark>,
    /// The worn items, whose bones are not the model's.
    pub(super) worn: Worn<'w, 's>,
    /// The rings of poison made.
    pub(super) rings: MessageWriter<'w, crate::poison_rings::Made>,
    /// The guns' impacts.
    pub(super) impacts: MessageWriter<'w, crate::gun_fires::Impact>,
    /// The dungeons' places.
    pub(super) dungeons: Option<Res<'w, crate::daynight::Dungeons>>,
    /// The items in the creatures' hands.
    pub(super) wielded: Query<
        'w,
        's,
        (
            Entity,
            &'static crate::npcs::Wielded,
            &'static crate::models::OrderedWith,
        ),
    >,
    /// Every entity's place.
    pub(super) places: Query<'w, 's, &'static GlobalTransform>,
    /// The combo that runs, under which the arts that would end before the combo's runner gives
    /// its next step play on ([`Around::combo_runs`]).
    pub(super) combo: Option<Res<'w, crate::combos::ComboRun>>,
    /// The hero's creature kind and trampling horses for `0x4F7E10`/`0x54A6D0` step checks.
    pub(super) hero: Option<Res<'w, crate::hero::Hero>>,
    pub(super) tramplers: Query<'w, 's, (), With<crate::trample::Trampling>>,
    /// The loaded game tables (`tables/items.ron` for [`arts::RING_ITEM`]'s reach).
    pub(super) data: Option<Res<'w, crate::game::Data>>,
}

impl Around<'_, '_> {
    /// Whether a combo runs, its runner holding the step's art until it gives the next step or
    /// ends the combo (`0x4FE870`; docs/re/arts.md, "A hero's combos").
    pub(super) fn combo_runs(&self) -> bool {
        self.combo
            .as_deref()
            .is_some_and(|combo| combo.running.is_some())
    }
}

/// The hero's own parts that its order and its art read and change, beside [`Around`].
pub(super) struct Parts<'a, 'w> {
    /// The hero.
    pub(super) hero: Entity,
    /// Its order.
    pub(super) making: &'a Making,
    /// Its fight's values.
    pub(super) combat: Option<&'a Combat>,
    /// Its size, whose reach with a creature's its strikes take (`0x4DBC60`, #642).
    pub(super) size: u32,
    /// What it holds.
    pub(super) holding: Option<&'a fight::Holding>,
    /// The Dwarf's frenzy.
    pub(super) frenzy: Option<&'a fight::Frenzy>,
    /// Its base values.
    pub(super) base: Option<&'a fight::Base>,
    /// The effects on it.
    pub(super) effects: Option<&'a crate::effects::Effects>,
    /// Whether it walks to its art's distance ([`OnTheWay`]).
    pub(super) on_the_way: bool,
    /// Whether it rides: from the saddle its spells take the rider's clips and its `Hardhit` the rider's 194 (#2302), and its orders turn the horse with it (#4045).
    pub(super) riding: bool,
    /// Whether a child's shoo holds the hero's fight stance (`ai::Shoos`).
    pub(super) shooed: bool,
    /// The hero's step passability (`0x4F7E10`, `0x4EBCA0`, `0x54A6D0`).
    pub(super) pass: crate::hero::HeroPass,
    /// The type of the horse it rides, which a shot's turn of it reads, else 0.
    pub(super) mount: u32,
    /// How many times as long set 59 makes the Daemon's 1094 last (#3136).
    pub(super) flight_times: f32,
    /// Where it stands as its order runs.
    pub(super) here: Vec3,
    /// Its clips.
    pub(super) clips: &'a Clips,
    /// Whether it is day, or no clock runs.
    pub(super) by_day: bool,
    /// Its transform.
    pub(super) transform: Mut<'a, Transform>,
    /// Its body: its floor, its order to walk and its level.
    pub(super) body: Mut<'a, Body>,
    /// Its model's clips' player.
    pub(super) player: Mut<'a, AnimationPlayer>,
    /// Its clips' blends.
    pub(super) transitions: Mut<'a, AnimationTransitions>,
    /// Its arts and their regeneration.
    pub(super) arts: &'a mut ResMut<'w, HeroArts>,
}

impl Parts<'_, '_> {
    /// What ends the hero's art ([`end_art`]).
    pub(super) fn end(&self) -> impl Fn(&mut Commands) + use<> {
        let hero = self.hero;
        move |commands: &mut Commands| end_art(commands, hero)
    }

    /// What ends the hero's order that its launch test refuses (`0x51D840`): at its first run, as
    /// it stands ([`refuse_art`]), so that a running combo gives its next step; on its walk as any
    /// end ([`end_art`]).
    pub(super) fn refuse(&self) -> impl Fn(&mut Commands) + use<> {
        let (hero, first) = (self.hero, !self.on_the_way);
        move |commands: &mut Commands| {
            if first {
                refuse_art(commands, hero);
            } else {
                end_art(commands, hero);
            }
        }
    }

    /// The reach of the hero and a creature, by their sizes (`0x4DBC60`, #642).
    pub(super) fn reach(&self) -> impl Fn(&Mind) -> u32 + use<> {
        let size = self.size;
        move |mind: &Mind| minds::reach(size, mind.size())
    }

    /// The hero's strike of its art in play on a target, at the art's factor and level.
    pub(super) fn hit(&self) -> impl Fn(Entity, &Playing) -> fight::Hit + use<> {
        let hero = self.hero;
        move |target: Entity, playing: &Playing| fight::Hit {
            fixed: None,
            kind: fight::Kind::Art,
            word: fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
            attacker: hero,
            target,
            share: playing.factor,
            ranged: false,
            art: Some(playing.level),
        }
    }
}

/// The art in play and where its clip stands in this frame, which [`advance`] gives the
/// functions of the styles.
pub(super) struct Act<'a> {
    /// The art in play.
    pub(super) playing: Mut<'a, Playing>,
    /// The share of its clip played.
    pub(super) done: f32,
    /// Whether it ends: at the second tick after its stance started (`arts::ends_after_stance`).
    pub(super) finished: bool,
    /// Whether its first clip has blended in (`Playing::blended`).
    pub(super) blended: bool,
    /// Whether the world ticks in this frame.
    pub(super) at_tick: bool,
    /// The clip the hero stands in after it, of what it holds now.
    pub(super) standing: AnimationNodeIndex,
    /// Whether the hero holds a gun.
    pub(super) gun_held: bool,
}

impl Act<'_> {
    /// Whether its executor's run goes on to the art's case in this frame: at a tick of the world,
    /// once its first clip has blended in (docs/re/arts.md, "The wait for the clip's blend").
    pub(super) fn ready(&self) -> bool {
        self.at_tick && self.blended
    }

    /// Whether a point of the clip, its share still to play, is due with `done` of it played:
    /// once it is [`Self::ready`] (`arts::due`).
    pub(super) fn due(&self) -> impl Fn(f32, f32) -> bool + use<> {
        let ready = self.ready();
        move |point: f32, done: f32| ready && arts::due(point, done)
    }
}

/// The hero's order (`0x4FD0F0`, [`order`]) and its art's action (the executors, `0x4FF0B0`,
/// `0x5038F0`): once its clip plays ([`advance`]), each style's function carries it out, the
/// spells' casts and the arts of each kind in a module of their own.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries as arguments"
)]
pub(super) fn make(
    mut around: Around,
    clips: Option<Res<Clips>>,
    mut arts: Option<ResMut<HeroArts>>,
    mut heroes: Query<
        (
            Entity,
            &mut Transform,
            &mut Body,
            &Making,
            Option<&mut Playing>,
            Option<&Combat>,
            Option<&hero::Size>,
            Option<&fight::Holding>,
            Option<&fight::Frenzy>,
            Option<&crate::riding::Seat>,
            Option<&fight::Base>,
            Option<&crate::effects::Effects>,
            Has<OnTheWay>,
            (
                Option<&crate::spells::Unseen>,
                Has<crate::attack::Striking>,
                Option<&crate::attack::Attack>,
                Option<&crate::talk::Talking>,
                Has<crate::ai::Shoos>,
            ),
        ),
        (
            Without<Dies>,
            Without<fight::Downed>,
            Without<fight::Pushed>,
        ),
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let (Some(clips), Some(arts)) = (clips, arts.as_mut()) else {
        return;
    };
    let by_day = around
        .clock
        .as_deref()
        .is_none_or(crate::daynight::Clock::is_day);
    for (
        hero,
        transform,
        body,
        making,
        playing,
        combat,
        size,
        holding,
        frenzy,
        seat,
        base,
        effects,
        on_the_way,
        (unseen, striking, attack, talking, shooed),
    ) in &mut heroes
    {
        let Some((player, transitions)) =
            clips.player.and_then(|player| players.get_mut(player).ok())
        else {
            continue;
        };
        let mount = seat
            .and_then(crate::riding::Seat::ridden)
            .and_then(|horse| around.creatures.get(horse).ok())
            .map_or(0, |(_, _, mind, _)| mind.creature);
        let charging = seat
            .and_then(crate::riding::Seat::ridden)
            .is_some_and(|horse| around.tramplers.contains(horse));
        let activity =
            crate::ai::hero_activity(striking, attack, Some(making), playing.is_some(), talking);
        let popup_stamped = talking.is_some_and(|talk| talk.is_hero_popup(hero));
        let pass = crate::hero::HeroPass::of(
            hero,
            around.hero.as_deref().map(|hero| hero.creature),
            (
                seat,
                charging,
                mount == opensacred_rules::horses::BOAT,
                effects,
            ),
            (unseen, holding, activity, popup_stamped),
        );
        let mut parts = Parts {
            hero,
            here: transform.translation,
            transform,
            body,
            making,
            combat,
            size: size.map_or(minds::SIZE, |size| size.0),
            holding,
            frenzy,
            base,
            effects,
            on_the_way,
            riding: pass.riding,
            shooed,
            pass,
            mount,
            flight_times: holding.map_or(1.0, |holding| holding.0.sets.flight_times()),
            player,
            transitions,
            clips: &clips,
            arts: &mut *arts,
            by_day,
        };
        let Some(playing) = playing else {
            order::order(&mut around, &mut parts);
            continue;
        };
        let Some(mut act) = advance(&mut around, &mut parts, playing) else {
            continue;
        };
        match act.playing.style {
            Style::Cast(_) => magic::cast(&mut around, &mut parts, &mut act),
            Style::Kiss => vampiress::kiss(&mut around, &mut parts, &mut act),
            Style::Dominate => vampiress::dominate(&mut around, &mut parts, &mut act),
            Style::Trap => magic::trap(&mut around, &mut parts, &mut act),
            Style::Bats => vampiress::bats(&mut around, &mut parts, &mut act),
            Style::MasterBite => vampiress::master_bite(&mut around, &mut parts, &mut act),
            Style::Raise => vampiress::raise(&mut around, &mut parts, &mut act),
            Style::Summon => vampiress::summon(&mut around, &mut parts, &mut act),
            Style::Bite => vampiress::bite(&mut around, &mut parts, &mut act),
            Style::Backbreaker => kicks::backbreaker(&mut around, &mut parts, &mut act),
            Style::Dash => vampiress::dash(&mut around, &mut parts, &mut act),
            Style::Changeling => vampiress::changeling(&mut around, &mut parts, &mut act),
            Style::Panther => leaps::panther(&mut around, &mut parts, &mut act),
            Style::Viper => kicks::viper(&mut around, &mut parts, &mut act),
            Style::Roar => kicks::roar(&mut around, &mut parts, &mut act),
            Style::Hurl => kicks::hurl(&mut around, &mut parts, &mut act),
            Style::Throw => kicks::throw(&mut around, &mut parts, &mut act),
            Style::Sweep => strikes::sweep(&mut around, &mut parts, &mut act),
            Style::Flamer | Style::Mortar | Style::Cannon => {
                guns::guns(&mut around, &mut parts, &mut act)
            }
            Style::Ring | Style::Fan | Style::Breath => {
                magic::ring_fan_breath(&mut around, &mut parts, &mut act)
            }
            Style::Charge => leaps::charge(&mut around, &mut parts, &mut act),
            Style::Jump => leaps::jump(&mut around, &mut parts, &mut act),
            // The multi-shot ends as it starts, without a clip.
            Style::Volley | Style::Arrow => end_art(&mut around.commands, parts.hero),
            // Its strikes are `blades`'; it ends with its clip.
            Style::Blades => {
                if act.finished {
                    end_art(&mut around.commands, parts.hero);
                }
            }
            Style::Smite => strikes::smite(&mut around, &mut parts, &mut act),
            Style::Boon
            | Style::Frenzy
            | Style::Bolts
            | Style::Glance
            | Style::Ward
            | Style::WardSpells
            | Style::Form => boons::boon(&mut around, &mut parts, &mut act),
            Style::Attacke => strikes::attacke(&mut around, &mut parts, &mut act),
            Style::Kick => kicks::kick(&mut around, &mut parts, &mut act),
            Style::Hardhit => strikes::hardhit(&mut around, &mut parts, &mut act),
            Style::Rundum | Style::Whirl => strikes::rundum(&mut around, &mut parts, &mut act),
        }
    }
}

/// What a walk ordered while an art plays does at this frame ([`walk_ordered`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum WalkOrdered {
    /// It is lost: the maker's `+0x200` bit `0x10` holds.
    Lost,
    /// It waits for the world's next tick.
    Waits,
    /// It takes the action from the art, and the hero walks off; `ends_flight`, a flight under
    /// way ends with the art where it has brought the hero.
    Takes {
        /// Whether the flight under way, if any, ends with the art.
        ends_flight: bool,
    },
}

/// What a walk ordered while `playing` of the art `art` plays does, `at_tick` whether the world
/// ticks in this frame: lost while the maker's `+0x200` bit `0x10` holds ([`Playing::holds_bit`],
/// `0x52EE6B`), the jumps' flights to their landing among them; else, at the world's next tick, it
/// takes the action, before the art's act or after it (`0x4EE030`), in the Vampiress's claw jump
/// 1032's flight too, which ends where it has brought her; but the Dark Elf's leap flies on, and
/// the hero walks on from its landing (`hero::run`; docs/re/arts.md, "A walk while an art plays",
/// "The click after the act", #4123).
pub(super) fn walk_ordered(playing: &Playing, art: u16, at_tick: bool) -> WalkOrdered {
    if playing.holds_bit(art) {
        WalkOrdered::Lost
    } else if at_tick {
        WalkOrdered::Takes {
            ends_flight: playing.style != Style::Panther,
        }
    } else {
        WalkOrdered::Waits
    }
}

/// The art in play brought to this frame: a walk ordered while it plays, its clip after a load or
/// under a new graph, and its stance once its clip's end blends into it; its [`Act`], or none
/// where it has ended.
pub(super) fn advance<'a>(
    around: &mut Around,
    parts: &mut Parts,
    mut playing: Mut<'a, Playing>,
) -> Option<Act<'a>> {
    let end = parts.end();
    let Around {
        commands,
        tick,
        speed,
        rules,
        animations,
        factors,
        graphs,
        leaps,
        heights,
        nearest,
        ..
    } = around;
    let Parts {
        hero,
        making,
        combat,
        holding,
        frenzy,
        effects,
        riding,
        shooed,
        clips,
        ref mut transform,
        ref mut body,
        ref mut player,
        ref mut transitions,
        ref mut arts,
        ..
    } = *parts;
    // A walk ordered while it plays (`walk_ordered`); a walk's point may lie however far
    // (docs/decisions/arts.md, "Walk to a point beyond 2,000 taken").
    if body.ordered() {
        match walk_ordered(&playing, making.art, tick.seconds.is_some()) {
            WalkOrdered::Lost => body.stop(),
            WalkOrdered::Waits => {}
            WalkOrdered::Takes { ends_flight } => {
                info!("making: a walk takes the action from {}", making.art);
                cut_art(commands, hero);
                // Out of its flight, on the ground under where it has brought the hero, as a
                // cell that stops it puts it (`flights::leap`).
                if ends_flight && leaps.contains(hero) {
                    let at = transform.translation;
                    transform.translation.y =
                        heights.standing(at.x, at.z, body.level()).unwrap_or(at.y);
                    commands.entity(hero).remove::<Leap>();
                }
                return None;
            }
        }
    }
    let at_tick = tick.seconds.is_some();
    // The world's ticks since its last act and since its stance started, each counted at
    // the ticks after it.
    if at_tick {
        let Playing { acted, stance, .. } = &mut *playing;
        for ticks in [acted, stance].into_iter().flatten() {
            *ticks = ticks.saturating_add(1);
        }
    }
    // The clip the hero stands in after the art, of what it holds now
    // (docs/decisions/arts.md, "Stance after an art of what the hero holds then").
    let standing = clips.standing(nearest, holding, (riding, effects, shooed));
    // A loaded save's art plays its clip again from its start at its own rate
    // (docs/decisions/fight.md, "Clips at their own rate after a load").
    if std::mem::take(&mut playing.resume) {
        transitions
            .play(player, playing.node, Duration::ZERO)
            .set_speed(playing.rate());
        playing.graph = clips.graph_id();
        playing.clip = clips.clip_at(playing.node).cloned();
    } else if playing.graph != clips.graph_id() && playing.stance.is_some() {
        // The hero's clips made anew while its stance blends in: the new graph's stance at
        // once.
        let factor = factors.of_node(Some(&**graphs), clips.graph(), standing);
        transitions
            .play(player, standing, Duration::ZERO)
            .repeat()
            .set_speed(speed.0 * factor);
        playing.graph = clips.graph_id();
    } else if playing.graph != clips.graph_id() {
        // The hero's clips made anew under it, its model kept, as the BFG comes into the
        // Seraphim's hands at her 1018's act (`arsenal`): its clip plays on in the new graph
        // from where it was, as the original's plays on to its end (`0x503B52`, #4065).
        // A new model, the Vampiress's change of form, plays its own clip of the art's
        // slot from the time the old one had reached, at the art's rate: the original's
        // change keeps the clip's time and puts it back on the new model's same slot
        // (`0x557040`, #4124).
        let kept = playing
            .clip
            .as_ref()
            .and_then(|clip| Some((clips.node_of(clip)?, clip.clone())));
        let slots = || {
            let art = clips.arts.iter().find(|art| art.style == playing.style)?;
            Some((art.node?, art.clip.clone()?))
        };
        if let Some((node, clip)) = kept.or_else(slots) {
            let rate = playing.rate();
            transitions
                .play(player, node, Duration::ZERO)
                .seek_to(playing.played)
                .set_speed(rate);
            playing.node = node;
            playing.length = animations
                .get(&clip)
                .map_or(playing.length, AnimationClip::duration)
                .max(0.01);
            playing.seconds = playing.length / rate.max(f32::EPSILON);
            playing.clip = Some(clip);
        }
        playing.graph = clips.graph_id();
    }
    // Its clip, gone once the stance after it has blended in.
    let clip = player
        .animation(playing.node)
        .map(|active| (active.seek_time(), active.speed()));
    let done = match clip {
        Some((seek, rate)) => {
            playing.played = seek;
            // The stance queued after its clip, of what the hero holds then, starts once
            // what is left of the clip is the stance's blend, 0.1 over the rate of the attack
            // speed, none after the jumps, at the rate 1.0 (docs/re/arts.md, "The art's end
            // and the stance after it", #4203, "The art's later clips").
            let left = (playing.length - seek).max(0.0) / rate.abs().max(f32::EPSILON);
            let quickened =
                fight::attack_speed(combat, frenzy, (arts.kind, effects, Some(&*rules)));
            let blend = arts::stance_blend(arts.kind, playing.style, quickened);
            if playing.stance.is_none() && arts::stance_starts(left, blend) {
                let factor = factors.of_node(Some(&**graphs), clips.graph(), standing);
                transitions
                    .play(player, standing, Duration::from_secs_f32(blend))
                    .repeat()
                    .set_speed(speed.0 * factor);
                playing.stance = Some(0);
            }
            seek / playing.length
        }
        None if playing.stance.is_some() => 1.0,
        None => {
            end(commands);
            return None;
        }
    };
    // Its executor runs at the world's ticks alone: it acts at the first tick past its share
    // of the clip, counted from the clip's start at a tick (docs/re/arts.md, "At the world's
    // ticks", #4135); it ends at the second tick after its stance started, the stance then
    // whole (`arts::ends_after_stance`, #4203). An attack ordered while it plays is taken at
    // the second tick after its last act (`Playing::act`), and its strike's clip ends the art
    // (`attack::engage`; docs/decisions/arts.md, "Art after its act ended by the attack's
    // strike", "A Ctrl click on the ground while an art plays"); the Vampiress's arts so too (`0x50E8D7`, `0x53AAAA`–`0x53AAC8`;
    // docs/re/arts.md, "Her arts' ends", "The click after the act", #4072). It acts only
    // once its first clip has blended in (`Playing::blended`, #4259).
    let finished = arts::ends_after_stance(playing.stance);
    let blended = playing.blended(done);
    let gun_held = holding.is_some_and(|holding| holding.0.gun);
    Some(Act {
        playing,
        done,
        finished,
        blended,
        at_tick,
        standing,
        gun_held,
    })
}

/// Whether an art's first run finds its way from `here` on the level `level` to its creature at
/// `target` ([`arts::first_run_tests_way`]): a walk's line of cells that `walkable` admits
/// (`0x4FCC80` with the target's id, its flag 0), or with a gun in the Dwarf's hands a line of
/// sight ([`in_sight`], its flag 1).
pub(super) fn first_run_way(
    (here, level): (Vec3, crate::terrain::Level),
    target: Vec3,
    gun: bool,
    (heights, dungeon): (&crate::terrain::Heights, bool),
    walkable: impl Fn(crate::paths::Cell, crate::terrain::Level) -> bool,
) -> bool {
    if gun {
        return in_sight(here, target, level, (heights, dungeon));
    }
    crate::paths::straight(here.xz(), target.xz(), |cell| {
        heights
            .straight_level(cell, level)
            .is_some_and(|at| walkable(cell, at))
    })
}

/// Whether a line of sight or of flight leads from `here` to `there`, tested on the level `level`:
/// the straight way of the flyer's flag (`0x4FCC80`), over the water and the fences, which the
/// Dwarf's gun arts ask at their order, at their first run and of the creatures his `Rundum`
/// gathers (`0x4FD40D`, `0x51852B`, `0x518760`), and a gun's shot of its target (`0x4DD2B4`,
/// `attack`).
pub(crate) fn in_sight(
    here: Vec3,
    there: Vec3,
    level: crate::terrain::Level,
    (heights, dungeon): (&crate::terrain::Heights, bool),
) -> bool {
    crate::paths::straight(here.xz(), there.xz(), |cell| {
        heights
            .straight_level(cell, level)
            .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
    })
}

/// The creatures that the Dwarf's `Rundum` with a gun, made from `here` on the level `level` at
/// `target`, gathers of the hero's list of hostiles `listed` (`crowd::Nearest`, nearest first:
/// each creature with its place, its reach with the hero and whether it lives and he may strike
/// it; `arts::gun_rundum_gathers`): up to three others alive that he may strike, nearer him than
/// 1,000 and in his line of sight ([`in_sight`]), in the list's order.
pub(super) fn gathers(
    (here, level, target): (Vec3, crate::terrain::Level, Entity),
    listed: impl IntoIterator<Item = (Entity, Vec3, u32, bool)>,
    (heights, dungeon): (&crate::terrain::Heights, bool),
) -> Vec<Entity> {
    let listed: Vec<(Entity, Vec3, Candidate)> = listed
        .into_iter()
        .enumerate()
        .map(|(index, (entity, at, reach, hostile))| {
            // The gathering asks only whether it lives and he may strike it.
            let candidate = Candidate {
                id: u32::try_from(index).unwrap_or(u32::MAX),
                distance: whole_distance(at, here),
                reach,
                hostile,
                alive: hostile,
            };
            (entity, at, candidate)
        })
        .collect();
    let of = |id: u32| usize::try_from(id).ok().and_then(|index| listed.get(index));
    let target = listed
        .iter()
        .find(|(entity, ..)| *entity == target)
        .map(|(_, _, candidate)| candidate.id);
    let candidates: Vec<Candidate> = listed.iter().map(|&(_, _, candidate)| candidate).collect();
    let sees = |candidate: &Candidate| {
        of(candidate.id).is_some_and(|&(_, at, _)| in_sight(here, at, level, (heights, dungeon)))
    };
    arts::gun_rundum_gathers(target, &candidates, sees)
        .into_iter()
        .filter_map(|id| of(id).map(|&(entity, ..)| entity))
        .collect()
}

/// The seconds from the start to the end of the clip in play, the main one of `transitions`, its
/// node's clip in `graph`: its length over its speed in `player` times its loops (`0x10001480`;
/// docs/re/effects.md, "The arts' streaks"), infinite for one that loops for ever, as the
/// original's stances, walks and runs of 10,000 loops end more than 10 s on; 0 for a stop's
/// stance ([`crate::hero::STOP_LOOPS`]), whose end lies so far on that the original's time comes
/// out 0 ms; none where it is not found.
pub(super) fn in_play(
    (player, transitions): (&AnimationPlayer, &AnimationTransitions),
    graph: Option<&AnimationGraph>,
    animations: &Assets<AnimationClip>,
) -> Option<f32> {
    let node = transitions.get_main_animation()?;
    let active = player.animation(node)?;
    let speed = active.speed().abs();
    let bevy::animation::graph::AnimationNodeType::Clip(clip) = &graph?.get(node)?.node_type else {
        return None;
    };
    let once = animations.get(clip)?.duration() / speed.max(f32::EPSILON);
    Some(match active.repeat_mode() {
        RepeatAnimation::Never => once,
        RepeatAnimation::Count(crate::hero::STOP_LOOPS) => 0.0,
        RepeatAnimation::Count(loops) => once * f32::from(u16::try_from(loops).unwrap_or(u16::MAX)),
        RepeatAnimation::Forever => f32::INFINITY,
    })
}

/// The sounds of the Dwarf's guns' objects at him, each once as it starts: the flames' 1016
/// `DWARF_FLAMMENWERFER` (`0x516C36`, `0x7B3EFB`), the mortar's grenade's 1018
/// `DWARF_MOERSER_ABSCHUSS` (`0x516A4A`, `0x7B577E`) and the cannon's flash's 1017
/// `DWARF_KANONE_ABSCHUSS` (`0x5172F0`, `0x7B4AD8`); their sights are `dwarf_fires`'.
pub(super) const FLAMER_SOUND: u32 = 2113;
pub(super) const MORTAR_SOUND: u32 = 2114;
pub(super) const CANNON_SOUND: u32 = 2116;

/// A gun's object's sound at `at`.
pub(super) fn gun_sound(points: &mut MessageWriter<crate::sfx::PlayAt>, sound: u32, at: Vec3) {
    points.write(crate::sfx::PlayAt {
        sound: crate::sfx::Of::Id(sound),
        point: at,
        rate: (0.5, crate::sfx::Roll::None),
        factor: 1.0,
    });
}

/// A whole number of world units as a float.
pub(super) fn to_f32(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// The Seraphim's whirling blow, whose bit `0x800000` spins her heading while it runs.
pub(super) const WHIRLING_BLOW: u16 = 1020;
/// How fast it spins her heading, in degrees a second (`0x890B54`).
pub(super) const WHIRL_SPIN: f32 = 1_000.0;

/// Spins the heading of a hero who makes the whirling blow 1020 by [`WHIRL_SPIN`] degrees a second
/// of the frame's time clockwise on the screen (from the grid's x toward its y, `0x594C8F`,
/// `0x450650`, `0x44DDC0`; docs/re/arts.md, "The Seraphim's", #3435).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
pub(super) fn spin(
    time: Res<Time>,
    mut heroes: Query<(&mut Transform, &Making), (With<Playing>, With<Body>)>,
) {
    for (mut transform, making) in &mut heroes {
        if making.art == WHIRLING_BLOW {
            let degrees =
                crate::npcs::degrees(transform.rotation * Vec3::X) + WHIRL_SPIN * time.delta_secs();
            transform.rotation = hero::facing(crate::npcs::heading(degrees));
        }
    }
}
