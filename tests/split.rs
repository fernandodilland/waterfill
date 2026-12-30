//! Whole numbers against exact fractions, and against giving the units one by one.

#![allow(missing_docs, clippy::cast_precision_loss, clippy::type_complexity)]

use proptest::prelude::*;
use waterfill::{Error, Want, split, split_in_place, split_with};

type Wants<'a> = &'a [(u64, u64, u32)];

/// The capacity, what each one wants, is promised and weighs, and what it gets. They are from a
/// different method in Python, with exact fractions.
const CASES: &[(u64, Wants, &[u64])] = &[
    (
        249,
        &[
            (4, 0, 4_039_338_545),
            (9, 1_044_625_038_370_994_296, 0),
            (66, 0, 2),
            (u64::MAX, 0, 1),
            (8, 0, 3),
        ],
        &[4, 9, 66, 162, 8],
    ),
    (
        300,
        &[
            (75, 9, 3_692_443_860),
            (90, 509_777_984_144_972_862, 2),
            (u64::MAX, 0, 3),
            (10, 0, 3),
        ],
        &[75, 90, 125, 10],
    ),
    (
        11_392_959_852_026_956_692,
        &[(u64::MAX, 0, 2), (98, 0, 2), (5, 0, 970_203_814), (1, 8, 3)],
        &[11_392_959_852_026_956_588, 98, 5, 1],
    ),
    (
        146,
        &[
            (51, 6, 2),
            (2_464_078_571_259_554_850, 0, 0),
            (u64::MAX, 9, 585_580_958),
        ],
        &[6, 0, 140],
    ),
    (
        17_632_924_020_153_319_814,
        &[
            (6, 9, 2),
            (1_761_817_634_885_894_011, 0, 1),
            (u64::MAX, 0, 1),
        ],
        &[6, 1_761_817_634_885_894_011, 15_871_106_385_267_425_797],
    ),
    (
        14_862_615_396_205_690_682,
        &[
            (31, 0, 2),
            (51, 0, 2),
            (8_740_647_104_017_273_925, 486_754_918_241_297_725, 3),
            (5, 402_167_397_196_433_862, 1),
        ],
        &[31, 51, 8_740_647_104_017_273_925, 5],
    ),
    (
        2,
        &[
            (u64::MAX, 0, 1),
            (0, 421_363_187_278_885_126, 0),
            (64, 2, 2),
        ],
        &[0, 0, 2],
    ),
    (
        9_394_672_084_846_770_971,
        &[
            (83, 0, 1),
            (1, 0, 0),
            (4, 0, 3),
            (14_348_712_263_778_259_816, 977_496_298_119_917_911, 0),
        ],
        &[83, 0, 4, 977_496_298_119_917_911],
    ),
];

fn with(capacity: u64, wants: Wants) -> Result<Vec<u64>, Error> {
    let want =
        |&(most, least, weight): &(u64, u64, u32)| Want::up_to(most).at_least(least).weight(weight);
    split_with(capacity, &wants.iter().map(want).collect::<Vec<_>>())
}

#[test]
fn same_as_fractions() {
    for (capacity, wants, shares) in CASES {
        assert_eq!(
            with(*capacity, wants).unwrap(),
            *shares,
            "{capacity} {wants:?}"
        );
    }
}

#[test]
fn edges() {
    assert_eq!(split(5, &[]), []);
    assert_eq!(split(0, &[3, 0]), [0, 0]);
    assert_eq!(split(5, &[0, 0]), [0, 0]);
    assert_eq!(split(2, &[9, 9, 9]), [1, 1, 0]);
    assert_eq!(
        split(u64::MAX, &[u64::MAX; 2]),
        [u64::MAX / 2 + 1, u64::MAX / 2]
    );
    assert_eq!(split(u64::MAX, &[u64::MAX]), [u64::MAX]);
    assert_eq!(with(5, &[]), Ok(vec![]));
    // The weight 0 does not get what is left.
    assert_eq!(with(9, &[(9, 2, 0), (3, 0, 1)]), Ok(vec![2, 3]));
    // A promise is never more than what it wants.
    assert_eq!(with(4, &[(3, 100, 1), (9, 0, 1)]), Ok(vec![3, 1]));
    assert_eq!(with(5, &[(9, 4, 1), (9, 2, 1)]), Err(Error::NotEnough(6)));
    assert_eq!(with(6, &[(9, 4, 1), (9, 2, 1)]), Ok(vec![4, 2]));
    let most = u64::MAX;
    assert_eq!(
        with(most, &[(most, most, 1); 2]),
        Err(Error::NotEnough(u128::from(most) * 2))
    );
    let shares = with(
        most,
        &[(most, 0, u32::MAX), (most, 0, 1), (most, 0, u32::MAX)],
    )
    .unwrap();
    assert_eq!(
        shares,
        [
            9_223_372_035_781_033_984,
            2_147_483_648,
            9_223_372_035_781_033_983
        ]
    );
    assert_eq!(split_with(7, &[Want::any(), 2.into()]), Ok(vec![5, 2]));
}

/// The step from a level to the next one can be the smallest one many times.
#[test]
fn powers_of_two() {
    let wants: Vec<_> = (0..64)
        .map(|power| 1_u64 << power)
        .chain([u64::MAX; 3])
        .collect();
    for capacity in [1, 1 << 20, (1 << 40) + 12_345, u64::MAX] {
        let shares = split(capacity, &wants);
        assert_eq!(shares.iter().sum::<u64>(), capacity);
        let level = shares[66];
        assert!(
            shares
                .iter()
                .zip(&wants)
                .all(|(share, want)| share == want || share - level <= 1)
        );
    }
}

/// Gives the units one by one, to the one that has less and wants more.
fn one_by_one(capacity: u64, wants: &[u64]) -> Vec<u64> {
    let mut shares = vec![0; wants.len()];
    for _ in 0..capacity {
        let more = (0..wants.len()).filter(|index| shares[*index] < wants[*index]);
        let Some(index) = more.min_by_key(|index| shares[*index]) else {
            break;
        };
        shares[index] += 1;
    }
    shares
}

fn any_number() -> impl Strategy<Value = u64> {
    prop_oneof![0_u64..10, 0_u64..1_000, any::<u64>(), Just(u64::MAX)]
}

proptest! {
    #[test]
    fn same_as_one_by_one(capacity in 0_u64..200, wants in prop::collection::vec(0_u64..50, 0..12)) {
        prop_assert_eq!(split(capacity, &wants), one_by_one(capacity, &wants));
    }

    #[test]
    fn all_the_ways_are_the_same(capacity in any_number(), wants in prop::collection::vec(any_number(), 0..12)) {
        let shares = split(capacity, &wants);
        let mut in_place = wants.clone();
        split_in_place(capacity, &mut in_place);
        prop_assert_eq!(&in_place, &shares);
        let wants: Vec<Want> = wants.into_iter().map(Want::from).collect();
        prop_assert_eq!(split_with(capacity, &wants), Ok(shares));
    }

    #[test]
    fn with_more_nobody_gets_less(capacity in 0_u64..u64::MAX, wants in prop::collection::vec(any_number(), 0..12)) {
        let (less, more) = (split(capacity, &wants), split(capacity + 1, &wants));
        prop_assert!(less.iter().zip(&more).all(|(less, more)| less <= more));
    }

    /// If one can get more, nobody with something to give has a higher level, except for the unit
    /// that cannot be divided.
    #[test]
    fn fair(
        capacity in any_number(),
        wants in prop::collection::vec((any_number(), prop_oneof![Just(0), any_number()], prop_oneof![0_u32..4, any::<u32>()]), 0..12),
    ) {
        let promised: u128 = wants.iter().map(|(most, least, _)| u128::from(*least.min(most))).sum();
        let Ok(shares) = with(capacity, &wants) else {
            prop_assert!(promised > u128::from(capacity));
            return Ok(());
        };
        let all: u128 = wants.iter().map(|(most, least, weight)| u128::from(if *weight > 0 { *most } else { *least.min(most) })).sum();
        prop_assert_eq!(shares.iter().map(|share| u128::from(*share)).sum::<u128>(), all.min(capacity.into()));
        for (&(most, least, weight), &share) in wants.iter().zip(&shares) {
            prop_assert!((least.min(most)..=most).contains(&share));
            if weight == 0 || share == most {
                continue;
            }
            for (&(other_most, other_least, other_weight), &other) in wants.iter().zip(&shares) {
                if other > other_least.min(other_most) {
                    let (a, b) = (u128::from(share) + 1, u128::from(other) - 1);
                    prop_assert!(b * u128::from(weight) < a * u128::from(other_weight));
                }
            }
        }
    }
}
