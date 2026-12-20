//! An `Attacke`'s targets and its ends (docs/re/arts.md, "An art in a strike", "Which arts end
//! at their act"): the creature it strikes at a hit point ([`attacke_target`]), what it does with
//! its target gone from the world ([`TargetGone`]), and the standing clip it ends with where no
//! target is left ([`attacke_end_blend`], [`attacke_end_counted`]).

use super::{ATTACKE_BEYOND, CLIP_BLEND, Candidate, JUMP_BLEND};

/// The creature that an `Attacke` strikes at a hit point of its clip (`0x4FF0B0`, `0x5038F0`):
/// its target while that lives within the reach and [`ATTACKE_BEYOND`], its hostility not asked;
/// else the first of the local hero's list of hostiles (`others`, nearest first, `0xAD3CE0`)
/// other than it that is hostile within them, which becomes its target (`0x4FF592`); none ends
/// the art (docs/re/arts.md, "An art in a strike").
pub fn attacke_target(target: Option<Candidate>, others: &[Candidate]) -> Option<u32> {
    let near = |c: &Candidate| c.distance <= c.reach + ATTACKE_BEYOND;
    if let Some(target) = target.filter(|c| c.alive && near(c)) {
        return Some(target.id);
    }
    let current = target.map(|t| t.id);
    others
        .iter()
        .find(|c| Some(c.id) != current && c.hostile && near(c))
        .map(|c| c.id)
}

/// What an `Attacke` does at a run that finds its target's id naming no object any more, a dying
/// or dead body still naming one (docs/re/arts.md, "Which arts end at their act").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetGone {
    /// It ends at the next tick, its clip playing on, without the combos' runner, so that a
    /// running combo ends: the Gladiator's 1059 and the Daemon's 1092 (`0x4FF827`, `0x4FF82E`,
    /// `0x5199E4`, `0x5199EB`).
    Ends,
    /// It goes on to its hit points, at each turning to the order's point and striking nothing,
    /// its act at its last: the Dwarf's 1080 without a gun (`0x514CA8`).
    Points,
    /// It strikes no more, nothing set at each run, and plays on to its stance: the Seraphim's
    /// 1071, the Dark Elf's 1067, the Wood Elf's 1063, the generic 1002 and the Vampiress's 1040
    /// and 1075 (`0x50661C`, `0x506B8F`, `0x50CC3F`, `0x50E6A5`, `0x512CE3`).
    PlaysOn,
}

/// What an `Attacke` of the hero of the kind `kind` does with its target gone from the world
/// ([`TargetGone`]).
pub fn attacke_target_gone(kind: u32) -> TargetGone {
    match kind {
        2 | 9 => TargetGone::Ends,
        8 => TargetGone::Points,
        _ => TargetGone::PlaysOn,
    }
}

/// The blend of the standing clip that an `Attacke` of a hero of the kind `kind` plays as it
/// finds no target left for its next strike and ends: 0.5 in the Gladiator's, the Seraphim's, the
/// Dark Elf's, the Dwarf's and the Daemon's executors (`0x4FF7EB`, `0x504051`, `0x506ED6`,
/// `0x514C83`, `0x5199B6`), 0.15 in the Wood Elf's, the Vampiress's and the generic one
/// (`0x50B33C`, `0x50EDBB`, `0x50D3EA`).
pub fn attacke_end_blend(kind: u32) -> f32 {
    if matches!(kind, 1 | 2 | 4 | 8 | 9) {
        CLIP_BLEND
    } else {
        JUMP_BLEND
    }
}

/// The ticks of the world already counted toward an `Attacke`'s end ([`ends_after_stance`](super::ends_after_stance)) as it
/// finds no target left for its next strike and plays the standing clip over its own
/// ([`attacke_end_blend`]), `kind` its hero's kind: the Dwarf's executor writes the sub-state 2
/// at once, so that the art ends at the next tick (`0x514C83`, `0x515507`); the others' clip
/// empties the queued stance, so that their next run ends it, at the second tick (`0x593320`;
/// docs/re/arts.md, "Which arts end at their act").
pub fn attacke_end_counted(kind: u32) -> u8 {
    if kind == 8 { 1 } else { 0 }
}
