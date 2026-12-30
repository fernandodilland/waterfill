//! The flows of a network against linear programs, and against the definition of fair.

#![allow(
    missing_docs,
    clippy::cast_precision_loss,
    clippy::float_cmp,
    clippy::type_complexity,
    clippy::unreadable_literal
)]

use proptest::prelude::*;

use waterfill::{Error, Network, split};

const INFINITY: f64 = f64::INFINITY;

type Flows<'a> = &'a [(&'a [usize], u32, f64)];

/// The capacities, the links, weight and limit of each flow, and what each one gets. They are from
/// repeated linear programs with `SciPy`, that maximize the lowest one, stop the ones that cannot get
/// more, and go on with the others.
const CASES: &[(&[f64], Flows, &[f64])] = &[
    (
        &[5.0, 20.0, 23.0],
        &[
            (&[1, 2], 1, INFINITY),
            (&[0, 1, 2], 1, INFINITY),
            (&[2], 2, INFINITY),
            (&[0, 1, 2], 7, 5.0),
            (&[0], 1, INFINITY),
        ],
        &[6.18518519, 0.555555556, 12.3703704, 3.88888889, 0.555555556],
    ),
    (
        &[3.0, 29.0, 4.0],
        &[
            (&[1, 2], 2, 11.0),
            (&[0, 1, 2], 7, 6.0),
            (&[0, 1, 2], 1, INFINITY),
            (&[0, 1], 1, 13.0),
        ],
        &[1.33333333, 2.33333333, 0.333333333, 0.333333333],
    ),
    (
        &[7.0, 18.0, 34.0],
        &[
            (&[0, 1, 2], 1, INFINITY),
            (&[0, 1], 1, 3.0),
            (&[1, 2], 1, INFINITY),
            (&[1], 2, INFINITY),
        ],
        &[3.75, 3.0, 3.75, 7.5],
    ),
    (
        &[24.0, 35.0, 31.0, 14.0],
        &[
            (&[1, 2, 3], 2, INFINITY),
            (&[1, 2], 3, INFINITY),
            (&[0, 1, 2, 3], 1, INFINITY),
            (&[1, 2, 3], 2, INFINITY),
            (&[0, 2, 3], 1, 1.0),
            (&[0, 1, 2, 3], 1, 2.0),
        ],
        &[4.4, 17.0, 2.2, 4.4, 1.0, 2.0],
    ),
    (
        &[16.0, 28.0, 18.0, 27.0],
        &[
            (&[0, 1], 7, INFINITY),
            (&[0, 1], 3, INFINITY),
            (&[1], 2, INFINITY),
            (&[2], 1, 8.0),
            (&[0, 2, 3], 1, 1.0),
            (&[2], 1, INFINITY),
        ],
        &[10.5, 4.5, 13.0, 8.0, 1.0, 9.0],
    ),
    (
        &[32.0, 26.0, 25.0, 34.0],
        &[
            (&[2], 1, INFINITY),
            (&[0, 1, 2], 2, INFINITY),
            (&[1, 2, 3], 1, INFINITY),
            (&[0, 1, 2], 3, INFINITY),
            (&[2], 2, 2.0),
            (&[0], 1, 4.0),
        ],
        &[3.28571429, 6.57142857, 3.28571429, 9.85714286, 2.0, 4.0],
    ),
];

fn network(capacities: &[f64], flows: Flows) -> Network {
    let mut network = Network::new(capacities);
    for (links, weight, most) in flows {
        network.flow(links).weight(*weight).up_to(*most);
    }
    network
}

#[test]
fn same_as_linear_programs() {
    for (capacities, flows, expected) in CASES {
        let shares = network(capacities, flows).solve().unwrap();
        assert_eq!(shares.len(), expected.len());
        for (share, expected) in shares.iter().zip(*expected) {
            assert!(
                (share - expected).abs() < 1e-6,
                "{capacities:?} {flows:?}: {shares:?}"
            );
        }
    }
}

#[test]
fn edges() {
    let solve = |capacities: &[f64], flows: Flows| network(capacities, flows).solve();
    assert_eq!(solve(&[], &[]), Ok(vec![]));
    assert_eq!(solve(&[5.0], &[]), Ok(vec![]));
    assert_eq!(solve(&[], &[(&[], 1, 7.0)]), Ok(vec![7.0]));
    assert_eq!(
        solve(&[0.0, 5.0], &[(&[0, 1], 1, INFINITY), (&[1], 1, INFINITY)]),
        Ok(vec![0.0, 5.0])
    );
    assert_eq!(
        solve(
            &[6.0],
            &[(&[0], 1, 0.0), (&[0], 0, INFINITY), (&[0], 2, INFINITY)]
        ),
        Ok(vec![0.0, 0.0, 6.0])
    );
    // It goes through the same link two times.
    assert_eq!(
        solve(&[9.0], &[(&[0, 0], 1, INFINITY), (&[0], 1, INFINITY)]),
        Ok(vec![3.0, 3.0])
    );
    assert_eq!(
        solve(&[INFINITY, 4.0], &[(&[0, 1], 1, INFINITY), (&[0], 1, 9.0)]),
        Ok(vec![4.0, 9.0])
    );
    // The largest and the smallest weight, and the largest and the smallest capacity.
    let most = f64::from(u32::MAX);
    assert_eq!(
        solve(
            &[most + 1.0],
            &[(&[0], u32::MAX, INFINITY), (&[0], 1, INFINITY)]
        ),
        Ok(vec![most, 1.0])
    );
    assert_eq!(
        solve(
            &[1e-300, 1e300],
            &[(&[0], 1, INFINITY), (&[1], 1, INFINITY)]
        ),
        Ok(vec![1e-300, 1e300])
    );
}

#[test]
fn not_valid() {
    let error = |capacities: &[f64], flows: Flows| network(capacities, flows).solve().unwrap_err();
    assert_eq!(error(&[1.0, -1.0], &[]), Error::Capacity(1));
    assert_eq!(error(&[f64::NAN], &[]), Error::Capacity(0));
    assert_eq!(
        error(&[1.0], &[(&[0], 1, INFINITY), (&[0, 1], 1, 1.0)]),
        Error::Link { flow: 1, link: 1 }
    );
    assert_eq!(error(&[1.0], &[(&[0], 1, f64::NAN)]), Error::Limit(0));
    assert_eq!(error(&[1.0], &[(&[0], 1, -1.0)]), Error::Limit(0));
    assert_eq!(error(&[1.0], &[(&[], 1, INFINITY)]), Error::Endless(0));
    assert_eq!(
        error(&[INFINITY], &[(&[0], 1, INFINITY)]),
        Error::Endless(0)
    );
}

proptest! {
    /// It is fair if each flow has its limit, or goes through a full link where nobody gets more
    /// for its weight.
    #[test]
    fn fair(
        capacities in prop::collection::vec(prop_oneof![0.0..100.0, Just(0.0), Just(50.0), 1e-9..1e9], 1..8),
        flows in prop::collection::vec((
            prop::collection::vec(0_usize..8, 1..5), prop_oneof![1_u32..5, 1..=u32::MAX],
            prop_oneof![Just(INFINITY), 0.0..100.0, Just(10.0)],
        ), 0..20),
    ) {
        let flows: Vec<_> = flows.into_iter().map(|(links, weight, most)| {
            (links.into_iter().map(|link| link % capacities.len()).collect::<Vec<_>>(), weight, most)
        }).collect();
        let borrowed: Vec<_> = flows.iter().map(|(links, weight, most)| (&links[..], *weight, *most)).collect();
        let shares = network(&capacities, &borrowed).solve().unwrap();
        let users = |link: usize| flows.iter().zip(&shares).filter(move |(flow, _)| flow.0.contains(&link));
        let full = |link: usize| {
            let times = |links: &[usize]| links.iter().filter(|other| **other == link).count() as f64;
            let used: f64 = users(link).map(|(flow, share)| share * times(&flow.0)).sum();
            assert!(used <= capacities[link] * (1.0 + 1e-12), "link {link} is over its capacity");
            used >= capacities[link] * (1.0 - 1e-12)
        };
        for (flow, share) in flows.iter().zip(&shares) {
            prop_assert!((0.0..=flow.2).contains(share));
            let level = share / f64::from(flow.1);
            let highest = |link: usize| users(link).all(|(flow, share)| share / f64::from(flow.1) <= level * (1.0 + 1e-9));
            prop_assert!(*share == flow.2 || flow.0.iter().any(|link| full(*link) && highest(*link)));
        }
    }

    #[test]
    fn one_link_is_a_split(capacity in 0_u64..1_000, wants in prop::collection::vec(0_u64..200, 0..12)) {
        let mut network = Network::new(&[capacity as f64]);
        for want in &wants {
            network.flow(&[0]).up_to(*want as f64);
        }
        for (exact, whole) in network.solve().unwrap().iter().zip(split(capacity, &wants)) {
            prop_assert!((exact - whole as f64).abs() < 1.0);
        }
    }
}
