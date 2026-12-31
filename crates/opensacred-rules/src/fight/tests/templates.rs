//! Tests of [`Templates::make`], [`Templates::make_with_kind`] and [`Templates::raise`] (docs/re/items.md, "The item maker `0x5D5080`").

use opensacred_data::tables::{BalanceValue, BalanceVariable};

use super::*;

#[test]
fn templates_raise_sets_difficulty_and_both_make_and_raise_use_balance_spawn_and_word_38() {
    let mut template = dagger_template();
    template.words[38] = 31;
    let mut record = opensacred_data::tables::Weapon {
        id: 1712,
        parent: 0,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: blade(),
    };
    // Explicit family byte `+0x85 = 0` in Weapon.pak so `make` must take template `words[38]`.
    record.words_84[0] = 0;

    let balance = Balance {
        variables: vec![
            BalanceVariable {
                name: "SpawnWeaponMin".to_owned(),
                offset: 0,
                value: BalanceValue::F32(50.0),
            },
            BalanceVariable {
                name: "SpawnWeaponMax".to_owned(),
                offset: 0,
                value: BalanceValue::F32(350.0),
            },
        ],
        ..Balance::default()
    };
    let default_templates = Templates::new(&[template.clone()], &[record.clone()]);
    let custom_templates = Templates::new(&[template], &[record]).with_balance(Some(&balance));

    // `make` reads template `words[38]` low byte for `values.family` and uses `self.spawn`.
    let made_default = default_templates
        .make(1712, 20, (Difficulty::Bronze, 0), &mut Rng::of(51, 39, 0))
        .unwrap();
    let made_custom = custom_templates
        .make(1712, 20, (Difficulty::Bronze, 0), &mut Rng::of(51, 39, 0))
        .unwrap();
    assert_eq!(made_default.family, 31);
    assert_eq!(made_custom.family, 31);
    let default_sum: f32 = made_default.damage.iter().map(|d| d[1]).sum();
    let custom_sum: f32 = made_custom.damage.iter().map(|d| d[1]).sum();
    assert!(
        custom_sum > default_sum * 1.3,
        "custom spawn bounds must raise budget: {custom_sum} vs {default_sum}"
    );

    // `raise` sets `values.difficulty` (`1..=5`) and scales by `self.spawn` using `half + resistances`.
    let base = ItemValues {
        damage: [[20.0, 30.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [10.0, 0.0, 0.0, 0.0],
        scale: 50,
        ..ItemValues::default()
    };
    for (difficulty, expected_code) in [
        (Difficulty::Bronze, 1),
        (Difficulty::Silver, 2),
        (Difficulty::Gold, 3),
        (Difficulty::Platinum, 4),
        (Difficulty::Niobium, 5),
    ] {
        let (raised, _) = default_templates
            .raise(1712, &base, (10, 40, difficulty))
            .unwrap();
        assert_eq!(raised.difficulty, expected_code);
    }
    let (raised_default, _) = default_templates
        .raise(1712, &base, (10, 40, Difficulty::Gold))
        .unwrap();
    // `f = 25 + 250 * 0.40 = 125`, `budget = 62.5`, `before = 25 + 10 = 35`, `r = 62.5 / 35`.
    assert_eq!(raised_default.damage[0], [36.0, 54.0]);
    assert_eq!(raised_default.resistance[0], 18.0);
    let (raised_custom, _) = custom_templates
        .raise(1712, &base, (10, 40, Difficulty::Gold))
        .unwrap();
    assert_eq!(raised_custom.difficulty, 3);
    assert!(
        raised_custom.damage[0][1] > raised_default.damage[0][1],
        "custom spawn bounds must raise scaled damage: {:?} vs {:?}",
        raised_custom.damage[0],
        raised_default.damage[0]
    );
}

#[test]
fn make_with_kind_collapses_all_four_most_damages_into_one_kind() {
    // Force multiple damage kinds (physical + fire + magic, and physical + poison) plus
    // non-zero resistance so collapse across every kind is clearly observable.
    let mut template = dagger_template();
    template.words[8..11].copy_from_slice(&[100, 30, 30]);
    template.words[11..14].copy_from_slice(&[100, 20, 20]);
    template.words[14..17].copy_from_slice(&[100, 25, 25]);
    template.words[17..20].copy_from_slice(&[0, 0, 0]);
    template.words[20..23].copy_from_slice(&[100, 10, 10]);
    let templates = Templates::new(&[template.clone()], &[]);

    let plain = templates
        .make_with_kind(
            1712,
            20,
            (Difficulty::Bronze, 0),
            0,
            &mut Rng::of(51, 39, 0),
        )
        .unwrap();
    let expected_sum: f32 = plain.damage.iter().map(|d| d[1]).sum();
    assert!(
        plain.damage[0][1] > 0.0 && plain.damage[1][1] > 0.0 && plain.damage[2][1] > 0.0,
        "{:?}",
        plain.damage
    );
    assert!(plain.resistance[0] > 0.0);

    for (damage_kind, target_index) in [(1_u8, 0_usize), (2, 1), (3, 2), (4, 3), (5, 0)] {
        let collapsed = templates
            .make_with_kind(
                1712,
                20,
                (Difficulty::Bronze, 0),
                damage_kind,
                &mut Rng::of(51, 39, 0),
            )
            .unwrap();
        for (i, &pair) in collapsed.damage.iter().enumerate() {
            // Least damages and resistances stay untouched.
            assert_eq!(pair[0], plain.damage[i][0], "kind {damage_kind} least[{i}]");
            if i == target_index {
                assert_eq!(pair[1], expected_sum, "kind {damage_kind} most[{i}]");
            } else {
                assert_eq!(pair[1], 0.0, "kind {damage_kind} zeroed most[{i}]");
            }
        }
        assert_eq!(collapsed.resistance, plain.resistance);
    }

    // Also verify poison most damage (`damage[3][1]`) contributes to the collapsed sum.
    template.words[11..14].copy_from_slice(&[0, 0, 0]);
    template.words[14..17].copy_from_slice(&[0, 0, 0]);
    template.words[17..20].copy_from_slice(&[100, 40, 40]);
    let poison_templates = Templates::new(&[template], &[]);
    let plain_poison = poison_templates
        .make_with_kind(
            1712,
            20,
            (Difficulty::Bronze, 0),
            0,
            &mut Rng::of(51, 39, 0),
        )
        .unwrap();
    assert!(plain_poison.damage[0][1] > 0.0 && plain_poison.damage[3][1] > 0.0);
    let collapsed_poison = poison_templates
        .make_with_kind(
            1712,
            20,
            (Difficulty::Bronze, 0),
            2,
            &mut Rng::of(51, 39, 0),
        )
        .unwrap();
    assert_eq!(
        collapsed_poison.damage[1][1],
        plain_poison.damage[0][1] + plain_poison.damage[3][1]
    );
    assert_eq!(collapsed_poison.damage[3][1], 0.0);
    assert_eq!(collapsed_poison.damage[3][0], plain_poison.damage[3][0]);
}

#[test]
fn min_level_factor_and_word_39_level_floor_govern_cap_triples_and_magic_bonus() {
    use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};

    let balance_with = |factor: f32| {
        let mut balance = Balance::default();
        balance.variables.push(BalanceVariable {
            name: "MinLevelFactor".into(),
            offset: 0,
            value: BalanceValue::F32(factor),
        });
        // Effect 801 (index 1): norm[2] = 10.0, norm[4] = 1.0 -> bonus scales with effective level.
        balance
            .effect_norms
            .push(opensacred_data::tables::EffectNorm {
                slot: 1,
                values: [0.0, 0.0, 10.0, 0.0, 1.0, 1.0],
            });
        balance
    };

    // Default `Templates` keeps `spawn = [25, 275]`, `min_level_factor = 0.8`, `level_cap = 270`.
    let default_tpl = Templates::default();
    assert_eq!(default_tpl.min_level_factor(), 0.8);
    assert_eq!(default_tpl.level_cap(), 270);
    assert_eq!(default_tpl.effective_level(9999, 300), 270);

    let mut tpl = WeaponModifier {
        id: 0,
        words: vec![0_u32; 53],
        entries: vec![[100, 801, 0x0014_0014, 0, 20, 10]],
    };
    tpl.words[0] = 1712;
    tpl.words[5] = 1;
    tpl.words[6] = 50;
    tpl.words[8..11].copy_from_slice(&[100, 100, 100]);
    tpl.words[39] = 40;
    // Triple 0: chance 100, divisor 5, id 102 (skill 2 at `eff_level / 5`).
    tpl.words[41] = 100;
    tpl.words[42] = 5;
    tpl.words[50] = 102;

    let mut tpl_no_floor = tpl.clone();
    tpl_no_floor.words[39] = 0;

    let mut tpl_neg_floor = tpl.clone();
    tpl_neg_floor.words[0] = 1713;
    tpl_neg_floor.words[39] = (-1_i32).cast_unsigned();

    let mut tpl_high_floor = tpl.clone();
    tpl_high_floor.words[0] = 1714;
    tpl_high_floor.words[39] = 300;

    let bal_default = balance_with(0.8);
    let bal_half = balance_with(0.5);
    let bal_zero = balance_with(0.0);
    let bal_neg = balance_with(-0.5);
    let bal_huge = balance_with(1000.0);

    let t_default = Templates::new(
        &[tpl.clone(), tpl_neg_floor.clone(), tpl_high_floor.clone()],
        &[],
    )
    .with_balance(Some(&bal_default));
    let t_no_floor = Templates::new(&[tpl_no_floor], &[]).with_balance(Some(&bal_default));
    let t_half = Templates::new(&[tpl.clone()], &[]).with_balance(Some(&bal_half));
    let t_zero = Templates::new(&[tpl.clone()], &[]).with_balance(Some(&bal_zero));
    let t_neg = Templates::new(&[tpl.clone()], &[]).with_balance(Some(&bal_neg));
    let t_huge = Templates::new(&[tpl], &[]).with_balance(Some(&bal_huge));

    assert_eq!(t_default.level_cap(), 270);
    assert_eq!(t_half.level_cap(), 432);
    assert_eq!(t_zero.min_level_factor(), 0.8);
    assert_eq!(t_neg.min_level_factor(), 0.8);
    assert_eq!(t_huge.level_cap(), 1);

    // Exact boundary tests for `effective_level`:
    // At 0.8: `40 * 0.8 = 32` -> 31 raises to `40 / 0.8 = 50`, 32 and 33 stay unchanged.
    assert_eq!(t_default.effective_level(1712, 10), 50);
    assert_eq!(t_default.effective_level(1712, 31), 50);
    assert_eq!(t_default.effective_level(1712, 32), 32);
    assert_eq!(t_default.effective_level(1712, 33), 33);
    assert_eq!(t_default.effective_level(1712, 300), 270);
    // Zero and negative `words[39]` do not raise; high `words[39]` clamps to `level_cap`.
    assert_eq!(t_no_floor.effective_level(1712, 0), 0);
    assert_eq!(t_default.effective_level(1713, 10), 10);
    assert_eq!(t_default.effective_level(1714, 10), 270);
    // At 0.5: `40 * 0.5 = 20` -> 19 raises to `40 / 0.5 = 80`, 20 stays 20, 500 clamps to 432.
    assert_eq!(t_half.effective_level(1712, 19), 80);
    assert_eq!(t_half.effective_level(1712, 20), 20);
    assert_eq!(t_half.effective_level(1712, 300), 300);
    assert_eq!(t_half.effective_level(1712, 500), 432);

    // `Templates::make` keeps `f` at clamped level 10 (identical physical damage to `tpl_no_floor`)
    // while running triples and magic bonus at effective level 50 (`40 / 0.8`).
    let floored = t_default
        .make(1712, 10, (Difficulty::Bronze, 0), &mut Rng::of(51, 39, 0))
        .unwrap();
    let unfloored = t_no_floor
        .make(1712, 10, (Difficulty::Bronze, 0), &mut Rng::of(51, 39, 0))
        .unwrap();
    assert_eq!(floored.damage, unfloored.damage);
    assert_eq!(floored.skill, [2, 10]); // 50 / 5
    assert_eq!(unfloored.skill, [2, 2]); // 10 / 5
    assert!(
        floored.bonuses[0].value > unfloored.bonuses[0].value,
        "{:?} <= {:?}",
        floored.bonuses[0],
        unfloored.bonuses[0]
    );

    // At level 300: `MinLevelFactor = 0.5` allows cap 432 (higher damage than 0.8's cap 270).
    let at_300_default = t_default
        .make(1712, 300, (Difficulty::Bronze, 0), &mut Rng::of(51, 39, 0))
        .unwrap();
    let at_300_half = t_half
        .make(1712, 300, (Difficulty::Bronze, 0), &mut Rng::of(51, 39, 0))
        .unwrap();
    assert!(at_300_half.damage[0][1] > at_300_default.damage[0][1]);
}

#[test]
fn templates_make_leaves_category_16_and_28_unchanged() {
    use opensacred_data::tables::{Item, Weapon, WeaponModifier};

    let item_rec = |slot: u32, category: u8| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: String::new(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let weapon_rec = |id: u32, parent: u32, dmg: u16| {
        let mut words_84 = vec![0_u16; 65];
        words_84[12] = dmg;
        words_84[16] = dmg;
        Weapon {
            id,
            parent,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c: [0; 8],
            words_84,
        }
    };
    let make_tpl = |id: u32| {
        let mut words = vec![0_u32; 53];
        words[0] = id;
        words[5] = 1;
        words[6] = 60;
        words[8..11].copy_from_slice(&[100, 100, 100]);
        WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }
    };
    let items = [item_rec(1712, 5), item_rec(4097, 16), item_rec(5400, 28)];
    let weapons = [
        weapon_rec(1712, 0, 11),
        weapon_rec(4097, 0, 17),
        weapon_rec(5400, 0, 23),
        weapon_rec(2100, 4097, 19),
        weapon_rec(2101, 1712, 13),
    ];
    let templates = Templates::new(&[make_tpl(1712), make_tpl(4097), make_tpl(5400)], &weapons)
        .with_items(&items);

    // Weapon (category 5) and its derived type 2101 are made by the item maker.
    assert!(
        templates
            .make(1712, 10, (Difficulty::Bronze, 0), &mut Rng::of(1, 2, 3))
            .is_some()
    );
    assert!(
        templates
            .make(2101, 10, (Difficulty::Bronze, 0), &mut Rng::of(1, 2, 3))
            .is_some()
    );

    // Category 16 (book/scroll), category 28 (rune), and derived item 2100 -> 4097 return None
    // from `make` and keep their static Weapon.pak record in `make_or_kept`.
    for (id, static_dmg) in [(4097, 17.0), (5400, 23.0), (2100, 19.0)] {
        assert!(
            templates
                .make(id, 10, (Difficulty::Bronze, 0), &mut Rng::of(1, 2, 3))
                .is_none(),
            "id={id}"
        );
        let kept = templates
            .make_or_kept(id, 10, (Difficulty::Bronze, 0), &mut Rng::of(1, 2, 3))
            .expect("static record kept");
        assert_eq!(kept.damage[0], [static_dmg, static_dmg], "id={id}");
    }
}
