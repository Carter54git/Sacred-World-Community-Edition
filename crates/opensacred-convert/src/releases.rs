//! The bows' and the crossbows' shots' clips whose arrows the converter lets go before the
//! original does (docs/decisions/fight.md, "Arrows leave the bow before it swings aside"): in
//! them the shooter has swung the bow aside by the clip's first fraction (`MotionDesc +0xA0`,
//! docs/02 §4.1), at which the original looses the arrow, so that it leaves beside the shooter;
//! here each takes the end of its drawn bow's hold instead, as
//! `tools/analysis/formats/bow_holds.py` measured it once (#3983).

/// The clips whose bow's hand has turned aside by more than 10 of the models' units by the
/// fraction, by their motions' names, each with the share of the clip at which its hold ends,
/// which `tables/motions.ron` gives as its `release`: the Wood Elf's three bows and the ice elves'
/// alike, the Seraphim's bow, the Gladiator's crossbow from the saddle and the `SHAR` archers' bow.
const RELEASES: [(&str, f32); 9] = [
    ("ELFF_ATTACK_BOGEN_A.GRN", 0.49),
    ("ELFF_ATTACK_BOGEN_B.GRN", 0.49),
    ("ELFF_ATTACK_BOGEN_C.GRN", 0.49),
    ("ICEF_ATTACK_BOGEN_A.GRN", 0.49),
    ("ICEF_ATTACK_BOGEN_B.GRN", 0.49),
    ("ICEF_ATTACK_BOGEN_C.GRN", 0.49),
    ("SERA_ATTACK_BOGEN_A.GRN", 0.69),
    ("GLAD_HORSE_ATTACK_ARMBRUST.GRN", 0.58),
    ("SHAR_ATTACK_BOGEN_A.GRN", 0.57),
];

/// The share of the clip of the motion named `name` at which its arrow leaves the bow, where the
/// converter repairs it; none for the other motions, whose arrows leave at their first fraction.
pub fn release(name: &str) -> Option<f32> {
    RELEASES
        .iter()
        .find(|(clip, _)| clip.eq_ignore_ascii_case(name))
        .map(|&(_, release)| release)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_repaired_clips_are_found_by_name_in_any_case() {
        assert_eq!(release("ELFF_ATTACK_BOGEN_A.GRN"), Some(0.49));
        assert_eq!(release("sera_attack_bogen_a.grn"), Some(0.69));
        assert_eq!(release("GLAD_HORSE_ATTACK_ARMBRUST.GRN"), Some(0.58));
        assert_eq!(release("ELFF_ATTACK_ARMBRUST_A.GRN"), None);
        assert_eq!(release("ELFF_ATTACK_1H_A.GRN"), None);
    }

    #[test]
    fn the_table_names_each_clip_once() {
        for (i, (clip, release)) in RELEASES.iter().enumerate() {
            assert!(
                RELEASES[i + 1..].iter().all(|(other, _)| other != clip),
                "{clip}"
            );
            assert!(*release > 0.0 && *release < 1.0, "{clip}");
        }
    }
}
